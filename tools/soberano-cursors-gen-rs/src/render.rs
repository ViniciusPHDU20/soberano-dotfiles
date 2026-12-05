use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};
use std::ptr;

use cairo::{Context, Format, ImageSurface};
use flate2::write::DeflateEncoder;
use flate2::Compression;

use crate::specs::{CursorSpec, GENERATOR_VERSION, SHAPES, WAIT_FRAME_MS, XCURSOR_SIZES};
use crate::svg::build_shape_svg;

#[repr(C)]
struct RsvgRectangle {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

extern "C" {
    fn rsvg_handle_new_from_data(
        data: *const u8,
        data_len: usize,
        error: *mut *mut c_void,
    ) -> *mut c_void;
    fn rsvg_handle_render_document(
        handle: *mut c_void,
        cr: *mut c_void,
        viewport: *const RsvgRectangle,
        error: *mut *mut c_void,
    ) -> i32;
    fn g_object_unref(object: *mut c_void);
    fn g_error_free(error: *mut c_void);
}

struct RsvgGuard(*mut c_void);
impl Drop for RsvgGuard {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { g_object_unref(self.0) };
        }
    }
}

/// Render an SVG string at `size_px x size_px` directly into premultiplied BGRA pixels (`Xcur` layout).
fn render_svg_bgra(svg_bytes: &[u8], size_px: u32) -> Result<Vec<u8>, String> {
    let mut err: *mut c_void = ptr::null_mut();
    let raw_handle = unsafe { rsvg_handle_new_from_data(svg_bytes.as_ptr(), svg_bytes.len(), &mut err) };
    if raw_handle.is_null() {
        if !err.is_null() {
            unsafe { g_error_free(err) };
        }
        return Err("Falha ao carregar SVG no librsvg".to_string());
    }
    let handle = RsvgGuard(raw_handle);

    let sz_i32 = size_px as i32;
    let mut surface = ImageSurface::create(Format::ARgb32, sz_i32, sz_i32)
        .map_err(|e| format!("Cairo ImageSurface error: {e}"))?;

    {
        let cr = Context::new(&surface).map_err(|e| format!("Cairo Context error: {e}"))?;
        let vp = RsvgRectangle {
            x: 0.0,
            y: 0.0,
            width: size_px as f64,
            height: size_px as f64,
        };
        let ok = unsafe {
            rsvg_handle_render_document(handle.0, cr.to_raw_none().cast::<c_void>(), &vp, &mut err)
        };
        if ok == 0 {
            if !err.is_null() {
                unsafe { g_error_free(err) };
            }
            return Err("Falha ao rasterizar SVG via rsvg_handle_render_document".to_string());
        }
    }

    surface.flush();
    let stride = surface.stride() as usize;
    let data = surface
        .data()
        .map_err(|e| format!("Cairo surface data lock error: {e}"))?;
    let row_bytes = (size_px as usize) * 4;
    let mut out = Vec::with_capacity((size_px as usize) * row_bytes);
    for y in 0..(size_px as usize) {
        let start = y * stride;
        out.extend_from_slice(&data[start..start + row_bytes]);
    }
    Ok(out)
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Write a valid `.hlc` ZIP archive (`meta.hl` + SVG files) using raw Deflate without shelling out.
fn write_hlc_zip(dst_path: &Path, entries: &[(&str, &[u8])]) -> Result<(), String> {
    struct CdRecord {
        name: Vec<u8>,
        crc: u32,
        comp_len: u32,
        uncomp_len: u32,
        offset: u32,
    }

    let mut out = BufWriter::new(File::create(dst_path).map_err(|e| e.to_string())?);
    let mut offset: u32 = 0;
    let mut records = Vec::with_capacity(entries.len());

    // Fixed reproducible DOS date/time (2026-12-05 12:00:00)
    let dos_time: u16 = 0x6000;
    let dos_date: u16 = ((2026 - 1980) << 9) | (12 << 5) | 5;

    for &(name, data) in entries {
        let name_bytes = name.as_bytes();
        let crc = crc32(data);
        let uncomp_len = data.len() as u32;

        let mut enc = DeflateEncoder::new(Vec::new(), Compression::default());
        enc.write_all(data).map_err(|e| e.to_string())?;
        let comp = enc.finish().map_err(|e| e.to_string())?;
        let comp_len = comp.len() as u32;

        let mut lfh = Vec::with_capacity(30 + name_bytes.len());
        lfh.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
        lfh.extend_from_slice(&20u16.to_le_bytes());
        lfh.extend_from_slice(&0u16.to_le_bytes());
        lfh.extend_from_slice(&8u16.to_le_bytes()); // Deflate
        lfh.extend_from_slice(&dos_time.to_le_bytes());
        lfh.extend_from_slice(&dos_date.to_le_bytes());
        lfh.extend_from_slice(&crc.to_le_bytes());
        lfh.extend_from_slice(&comp_len.to_le_bytes());
        lfh.extend_from_slice(&uncomp_len.to_le_bytes());
        lfh.extend_from_slice(&(name_bytes.len() as u16).to_le_bytes());
        lfh.extend_from_slice(&0u16.to_le_bytes());
        lfh.extend_from_slice(name_bytes);

        out.write_all(&lfh).map_err(|e| e.to_string())?;
        out.write_all(&comp).map_err(|e| e.to_string())?;

        records.push(CdRecord {
            name: name_bytes.to_vec(),
            crc,
            comp_len,
            uncomp_len,
            offset,
        });
        offset = offset
            .checked_add(lfh.len() as u32 + comp_len)
            .ok_or_else(|| "ZIP overflow".to_string())?;
    }

    let cd_offset = offset;
    let mut cd_size: u32 = 0;
    let ext_attr: u32 = 0o100644 << 16;

    for rec in &records {
        let mut cdh = Vec::with_capacity(46 + rec.name.len());
        cdh.extend_from_slice(&0x0201_4B50u32.to_le_bytes());
        cdh.extend_from_slice(&((3u16 << 8) | 20u16).to_le_bytes());
        cdh.extend_from_slice(&20u16.to_le_bytes());
        cdh.extend_from_slice(&0u16.to_le_bytes());
        cdh.extend_from_slice(&8u16.to_le_bytes());
        cdh.extend_from_slice(&dos_time.to_le_bytes());
        cdh.extend_from_slice(&dos_date.to_le_bytes());
        cdh.extend_from_slice(&rec.crc.to_le_bytes());
        cdh.extend_from_slice(&rec.comp_len.to_le_bytes());
        cdh.extend_from_slice(&rec.uncomp_len.to_le_bytes());
        cdh.extend_from_slice(&(rec.name.len() as u16).to_le_bytes());
        cdh.extend_from_slice(&0u16.to_le_bytes());
        cdh.extend_from_slice(&0u16.to_le_bytes());
        cdh.extend_from_slice(&0u16.to_le_bytes());
        cdh.extend_from_slice(&0u16.to_le_bytes());
        cdh.extend_from_slice(&ext_attr.to_le_bytes());
        cdh.extend_from_slice(&rec.offset.to_le_bytes());
        cdh.extend_from_slice(&rec.name);

        cd_size += cdh.len() as u32;
        out.write_all(&cdh).map_err(|e| e.to_string())?;
    }

    let count = records.len() as u16;
    let mut eocd = Vec::with_capacity(22);
    eocd.extend_from_slice(&0x0605_4B50u32.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());
    eocd.extend_from_slice(&count.to_le_bytes());
    eocd.extend_from_slice(&count.to_le_bytes());
    eocd.extend_from_slice(&cd_size.to_le_bytes());
    eocd.extend_from_slice(&cd_offset.to_le_bytes());
    eocd.extend_from_slice(&0u16.to_le_bytes());

    out.write_all(&eocd).map_err(|e| e.to_string())?;
    out.flush().map_err(|e| e.to_string())?;
    Ok(())
}

struct XcurFrame {
    nominal_size: u32,
    width: u32,
    height: u32,
    xhot: u32,
    yhot: u32,
    delay_ms: u32,
    bgra: Vec<u8>,
}

fn write_xcursor_frames(dst_path: &Path, frames: &[XcurFrame]) -> Result<(), String> {
    let ntoc = frames.len() as u32;
    let mut out = BufWriter::new(File::create(dst_path).map_err(|e| e.to_string())?);

    out.write_all(b"Xcur").map_err(|e| e.to_string())?;
    out.write_all(&16u32.to_le_bytes()).map_err(|e| e.to_string())?;
    out.write_all(&0x10000u32.to_le_bytes()).map_err(|e| e.to_string())?;
    out.write_all(&ntoc.to_le_bytes()).map_err(|e| e.to_string())?;

    let mut offset = 16u32 + ntoc * 12;
    for f in frames {
        out.write_all(&0xFFFD_0002u32.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&f.nominal_size.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&offset.to_le_bytes()).map_err(|e| e.to_string())?;
        offset += 36 + f.bgra.len() as u32;
    }

    for f in frames {
        out.write_all(&36u32.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&0xFFFD_0002u32.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&f.nominal_size.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&1u32.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&f.width.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&f.height.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&f.xhot.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&f.yhot.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&f.delay_ms.to_le_bytes()).map_err(|e| e.to_string())?;
        out.write_all(&f.bgra).map_err(|e| e.to_string())?;
    }

    out.flush().map_err(|e| e.to_string())?;
    Ok(())
}

/// Generate a complete dual cursor theme bundle (Hyprcursor SVG `.hlc` + Xcursor `[24, 32, 48]`).
pub fn generate_theme(spec: &CursorSpec, icons_root: &Path, force: bool) -> Result<PathBuf, String> {
    let theme_dir = icons_root.join(spec.theme_name);
    let stamp = theme_dir.join(format!(".soberano-gen-v{GENERATOR_VERSION}"));
    if !force
        && stamp.is_file()
        && theme_dir.join("cursors/left_ptr").is_file()
        && theme_dir.join("hyprcursors/left_ptr.hlc").is_file()
    {
        return Ok(theme_dir);
    }

    fs::create_dir_all(icons_root).map_err(|e| e.to_string())?;
    let stage = icons_root.join(format!(".stage_{}_{}", spec.key, std::process::id()));
    let _ = fs::remove_dir_all(&stage);

    let result = (|| -> Result<(), String> {
        let cursors_dir = stage.join("cursors");
        let hc_dir = stage.join("hyprcursors");
        fs::create_dir_all(&cursors_dir).map_err(|e| e.to_string())?;
        fs::create_dir_all(&hc_dir).map_err(|e| e.to_string())?;

        for shape in SHAPES {
            let frame_count = if shape.animated { 8 } else { 1 };
            let mut svg_files: Vec<(String, String)> = Vec::with_capacity(frame_count);
            let mut meta = format!(
                "resize_algorithm = none\nhotspot_x = {:.3}\nhotspot_y = {:.3}\n",
                shape.hot_x, shape.hot_y
            );

            for fidx in 0..frame_count {
                let fname = if shape.animated {
                    format!("{}_{fidx:02}.svg", shape.name)
                } else {
                    format!("{}.svg", shape.name)
                };
                let svg = build_shape_svg(spec, shape.name, fidx);
                if shape.animated {
                    meta.push_str(&format!("define_size = 0, {fname}, {WAIT_FRAME_MS}\n"));
                } else {
                    meta.push_str(&format!("define_size = 0, {fname}\n"));
                }
                svg_files.push((fname, svg));
            }
            for &alias in shape.aliases {
                meta.push_str(&format!("define_override = {alias}\n"));
            }

            // Package Hyprcursor SVG bundle (.hlc) purely in memory
            let mut zip_entries: Vec<(&str, &[u8])> = Vec::with_capacity(1 + svg_files.len());
            zip_entries.push(("meta.hl", meta.as_bytes()));
            for (fname, content) in &svg_files {
                zip_entries.push((fname.as_str(), content.as_bytes()));
            }
            write_hlc_zip(&hc_dir.join(format!("{}.hlc", shape.name)), &zip_entries)?;

            // Rasterize multi-DPI Xcursor binaries directly via librsvg + Cairo ARgb32
            let mut xframes = Vec::with_capacity(XCURSOR_SIZES.len() * frame_count);
            for &sz in &XCURSOR_SIZES {
                let xhot = ((shape.hot_x * (sz as f64)).round() as i64).clamp(0, (sz - 1) as i64) as u32;
                let yhot = ((shape.hot_y * (sz as f64)).round() as i64).clamp(0, (sz - 1) as i64) as u32;
                for (_, content) in &svg_files {
                    let bgra = render_svg_bgra(content.as_bytes(), sz)?;
                    xframes.push(XcurFrame {
                        nominal_size: sz,
                        width: sz,
                        height: sz,
                        xhot,
                        yhot,
                        delay_ms: if shape.animated { WAIT_FRAME_MS } else { 50 },
                        bgra,
                    });
                }
            }
            write_xcursor_frames(&cursors_dir.join(shape.name), &xframes)?;

            for &alias in shape.aliases {
                let dst = cursors_dir.join(alias);
                if !dst.exists() && fs::symlink_metadata(&dst).is_err() {
                    symlink(shape.name, &dst).map_err(|e| e.to_string())?;
                }
            }
        }

        fs::write(
            stage.join("manifest.hl"),
            format!(
                "name = {}\ndescription = {}\nversion = 1.{}\ncursors_directory = hyprcursors\n",
                spec.theme_name, spec.description, GENERATOR_VERSION
            ),
        )
        .map_err(|e| e.to_string())?;

        fs::write(
            stage.join("index.theme"),
            format!(
                "[Icon Theme]\nName={}\nComment={}\nInherits=hicolor\n",
                spec.theme_name, spec.description
            ),
        )
        .map_err(|e| e.to_string())?;

        fs::write(
            stage.join("cursor.theme"),
            format!(
                "[Icon Theme]\nName={}\nInherits={}\n",
                spec.theme_name, spec.theme_name
            ),
        )
        .map_err(|e| e.to_string())?;

        fs::write(stage.join(format!(".soberano-gen-v{GENERATOR_VERSION}")), "ok\n")
            .map_err(|e| e.to_string())?;

        Ok(())
    })();

    if let Err(e) = result {
        let _ = fs::remove_dir_all(&stage);
        return Err(e);
    }

    let backup = icons_root.join(format!(".{}.old.{}", spec.theme_name, std::process::id()));
    let _ = fs::remove_dir_all(&backup);
    if theme_dir.exists() {
        fs::rename(&theme_dir, &backup).map_err(|e| e.to_string())?;
    }
    if let Err(e) = fs::rename(&stage, &theme_dir) {
        let _ = fs::rename(&backup, &theme_dir);
        let _ = fs::remove_dir_all(&stage);
        return Err(e.to_string());
    }
    let _ = fs::remove_dir_all(&backup);
    Ok(theme_dir)
}
