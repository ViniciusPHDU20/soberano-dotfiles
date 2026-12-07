// ==============================================================================
// Captura de janelas via ext-image-copy-capture (Wayland staging).
//
// Cada toplevel é capturado direto da superfície exportada pelo compositor —
// inclusive janelas de workspaces que não estão na tela no momento — e o
// resultado já sai reduzido para o tamanho do card do overview.
// ==============================================================================

use std::collections::HashMap;
use std::fs::File;
use std::os::fd::{AsFd, FromRawFd};
use std::time::{Duration, Instant};

use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{wl_buffer, wl_registry, wl_shm, wl_shm_pool};
use wayland_client::{Connection, Dispatch, EventQueue, Proxy, QueueHandle};
use wayland_protocols::ext::foreign_toplevel_list::v1::client::{
    ext_foreign_toplevel_handle_v1::{self, ExtForeignToplevelHandleV1},
    ext_foreign_toplevel_list_v1::{self, ExtForeignToplevelListV1},
};
use wayland_protocols::ext::image_capture_source::v1::client::{
    ext_foreign_toplevel_image_capture_source_manager_v1::ExtForeignToplevelImageCaptureSourceManagerV1,
    ext_image_capture_source_v1::ExtImageCaptureSourceV1,
};
use wayland_protocols::ext::image_copy_capture::v1::client::{
    ext_image_copy_capture_frame_v1::{self, ExtImageCopyCaptureFrameV1},
    ext_image_copy_capture_manager_v1::{self, ExtImageCopyCaptureManagerV1},
    ext_image_copy_capture_session_v1::{self, ExtImageCopyCaptureSessionV1},
};

pub struct ToplevelInfo {
    pub identifier: String,
    pub app_id: String,
    pub title: String,
}

pub struct Preview {
    pub width: i32,
    pub height: i32,
    /// BGRA pré-multiplicado, pronto para `gdk::MemoryTexture`.
    pub bytes: Vec<u8>,
}

#[derive(Default)]
struct Slot {
    width: u32,
    height: u32,
    formats: Vec<u32>,
    done: bool,
    ready: bool,
    failed: bool,
    transform: u32,
}

#[derive(Default)]
struct State {
    slot: Slot,
    handles: Vec<ExtForeignToplevelHandleV1>,
    identifiers: HashMap<u32, String>,
    labels: HashMap<u32, (String, String)>,
}

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm::WlShm, ()> for State {
    fn event(
        _: &mut Self,
        _: &wl_shm::WlShm,
        _: wl_shm::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_shm_pool::WlShmPool, ()> for State {
    fn event(
        _: &mut Self,
        _: &wl_shm_pool::WlShmPool,
        _: wl_shm_pool::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<wl_buffer::WlBuffer, ()> for State {
    fn event(
        _: &mut Self,
        _: &wl_buffer::WlBuffer,
        _: wl_buffer::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtForeignToplevelListV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtForeignToplevelListV1,
        event: ext_foreign_toplevel_list_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let ext_foreign_toplevel_list_v1::Event::Toplevel { toplevel } = event {
            state.handles.push(toplevel);
        }
    }

    wayland_client::event_created_child!(State, ExtForeignToplevelListV1, [
        ext_foreign_toplevel_list_v1::EVT_TOPLEVEL_OPCODE => (ExtForeignToplevelHandleV1, ()),
    ]);
}

impl Dispatch<ExtForeignToplevelHandleV1, ()> for State {
    fn event(
        state: &mut Self,
        handle: &ExtForeignToplevelHandleV1,
        event: ext_foreign_toplevel_handle_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        let id = handle.id().protocol_id();
        match event {
            ext_foreign_toplevel_handle_v1::Event::Identifier { identifier } => {
                state.identifiers.insert(id, identifier);
            }
            ext_foreign_toplevel_handle_v1::Event::AppId { app_id } => {
                state.labels.entry(id).or_default().0 = app_id;
            }
            ext_foreign_toplevel_handle_v1::Event::Title { title } => {
                state.labels.entry(id).or_default().1 = title;
            }
            _ => {}
        }
    }
}

impl Dispatch<ExtForeignToplevelImageCaptureSourceManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ExtForeignToplevelImageCaptureSourceManagerV1,
        _: <ExtForeignToplevelImageCaptureSourceManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtImageCaptureSourceV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ExtImageCaptureSourceV1,
        _: <ExtImageCaptureSourceV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtImageCopyCaptureManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ExtImageCopyCaptureManagerV1,
        _: <ExtImageCopyCaptureManagerV1 as Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ExtImageCopyCaptureSessionV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtImageCopyCaptureSessionV1,
        event: ext_image_copy_capture_session_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_image_copy_capture_session_v1::Event::BufferSize { width, height } => {
                state.slot.width = width;
                state.slot.height = height;
            }
            ext_image_copy_capture_session_v1::Event::ShmFormat { format } => {
                state.slot.formats.push(format.into());
            }
            ext_image_copy_capture_session_v1::Event::Done => state.slot.done = true,
            ext_image_copy_capture_session_v1::Event::Stopped => state.slot.failed = true,
            _ => {}
        }
    }
}

impl Dispatch<ExtImageCopyCaptureFrameV1, ()> for State {
    fn event(
        state: &mut Self,
        _: &ExtImageCopyCaptureFrameV1,
        event: ext_image_copy_capture_frame_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        match event {
            ext_image_copy_capture_frame_v1::Event::Ready => state.slot.ready = true,
            ext_image_copy_capture_frame_v1::Event::Failed { .. } => state.slot.failed = true,
            ext_image_copy_capture_frame_v1::Event::Transform { transform } => {
                state.slot.transform = transform.into();
            }
            _ => {}
        }
    }
}

pub struct Capturer {
    queue: EventQueue<State>,
    state: State,
    qh: QueueHandle<State>,
    manager: ExtImageCopyCaptureManagerV1,
    source_manager: ExtForeignToplevelImageCaptureSourceManagerV1,
    shm: wl_shm::WlShm,
    _toplevel_list: ExtForeignToplevelListV1,
    _connection: Connection,
}

impl Capturer {
    pub fn new() -> Option<Self> {
        let connection = Connection::connect_to_env().ok()?;
        let (globals, mut queue) = registry_queue_init::<State>(&connection).ok()?;
        let qh = queue.handle();
        let mut state = State::default();

        let manager = globals.bind(&qh, 1..=1, ()).ok()?;
        let source_manager = globals.bind(&qh, 1..=1, ()).ok()?;
        let shm = globals.bind(&qh, 1..=1, ()).ok()?;
        let list: ExtForeignToplevelListV1 = globals.bind(&qh, 1..=1, ()).ok()?;

        // Handles e identificadores chegam nos primeiros roundtrips.
        for _ in 0..2 {
            queue.roundtrip(&mut state).ok()?;
        }

        Some(Self {
            queue,
            state,
            qh,
            manager,
            source_manager,
            shm,
            _toplevel_list: list,
            _connection: connection,
        })
    }

    pub fn toplevels(&mut self) -> Vec<ToplevelInfo> {
        let _ = self.queue.roundtrip(&mut self.state);
        self.state
            .handles
            .iter()
            .filter_map(|handle| {
                let id = handle.id().protocol_id();
                let identifier = self.state.identifiers.get(&id)?.clone();
                let (app_id, title) = self.state.labels.get(&id).cloned().unwrap_or_default();
                Some(ToplevelInfo {
                    identifier,
                    app_id,
                    title,
                })
            })
            .collect()
    }

    fn handle_for(&self, identifier: &str) -> Option<&ExtForeignToplevelHandleV1> {
        let wanted = identifier.to_string();
        self.state
            .handles
            .iter()
            .find(|handle| self.state.identifiers.get(&handle.id().protocol_id()) == Some(&wanted))
    }

    pub fn capture(
        &mut self,
        identifier: &str,
        target_width: i32,
        target_height: i32,
    ) -> Option<Preview> {
        if target_width <= 0 || target_height <= 0 {
            return None;
        }

        let handle = self.handle_for(identifier)?.clone();
        self.state.slot = Slot::default();

        let source = self
            .source_manager
            .create_source(&handle, &self.qh, ());
        let session = self.manager.create_session(
            &source,
            ext_image_copy_capture_manager_v1::Options::empty(),
            &self.qh,
            (),
        );

        let mut deadline = Instant::now() + Duration::from_secs(2);
        while !self.state.slot.done && !self.state.slot.failed {
            if Instant::now() > deadline {
                break;
            }
            if self.queue.roundtrip(&mut self.state).is_err() {
                break;
            }
        }

        let (width, height) = (self.state.slot.width, self.state.slot.height);
        if self.state.slot.failed || width == 0 || height == 0 {
            session.destroy();
            source.destroy();
            return None;
        }

        let format = pick_format(&self.state.slot.formats)?;
        let stride = (width * 4) as i32;
        let size = stride as usize * height as usize;
        let file = memfd(size)?;

        let pool = self.shm.create_pool(file.as_fd(), size as i32, &self.qh, ());
        let buffer = pool.create_buffer(
            0,
            width as i32,
            height as i32,
            stride,
            format,
            &self.qh,
            (),
        );

        let frame = session.create_frame(&self.qh, ());
        frame.attach_buffer(&buffer);
        frame.damage_buffer(0, 0, width as i32, height as i32);
        frame.capture();

        deadline = Instant::now() + Duration::from_secs(2);
        while !self.state.slot.ready && !self.state.slot.failed {
            if Instant::now() > deadline {
                break;
            }
            if self.queue.roundtrip(&mut self.state).is_err() {
                break;
            }
        }

        let pending_damage: Vec<(i32, i32, i32, i32)> = Vec::new();
        let _ = pending_damage;

        frame.destroy();
        buffer.destroy();
        pool.destroy();
        session.destroy();
        source.destroy();

        if !self.state.slot.ready {
            return None;
        }

        use std::os::unix::fs::FileExt;
        let mut bytes = vec![0u8; size];
        if file.read_exact_at(&mut bytes, 0).is_err() {
            return None;
        }

        let (sw, sh) = (width as usize, height as usize);
        let (dw, dh) = (target_width as usize, target_height as usize);
        let (bytes, sw, sh) = match rotate(&bytes, sw, sh, self.state.slot.transform) {
            Some((data, rw, rh)) => (data, rw, rh),
            None => (bytes, sw, sh),
        };

        // Janelas são opacas no overview (o ScreencopyView do QML também ignora
        // alfa). Alguns frames vêm com alfa zerado; força 255 em todos.
        let mut card = downscale(&bytes, sw, sh, dw, dh);
        for pixel in card.as_chunks_mut::<4>().0.iter_mut() {
            pixel[3] = 255;
        }

        Some(Preview {
            width: target_width,
            height: target_height,
            bytes: card,
        })
    }
}

fn pick_format(formats: &[u32]) -> Option<wl_shm::Format> {
    if formats.contains(&0) {
        Some(wl_shm::Format::Argb8888)
    } else if formats.contains(&1) {
        Some(wl_shm::Format::Xrgb8888)
    } else {
        formats
            .first()
            .copied()
            .and_then(|value| wl_shm::Format::try_from(value).ok())
    }
}

fn memfd(size: usize) -> Option<File> {
    let name = std::ffi::CString::new("soberano-overview").ok()?;
    let fd = unsafe { libc::memfd_create(name.as_ptr(), libc::MFD_CLOEXEC) };
    if fd < 0 {
        return None;
    }
    let file = unsafe { File::from_raw_fd(fd) };
    file.set_len(size as u64).ok()?;
    Some(file)
}

/// Desfaz a transformação que o compositor aplicou ao buffer.
fn rotate(data: &[u8], width: usize, height: usize, transform: u32) -> Option<(Vec<u8>, usize, usize)> {
    if transform == 0 {
        return None;
    }
    let mut out = vec![0u8; data.len()];
    match transform {
        2 | 6 => {
            for y in 0..height {
                for x in 0..width {
                    let src = (y * width + x) * 4;
                    let dst = ((height - 1 - y) * width + (width - 1 - x)) * 4;
                    out[dst..dst + 4].copy_from_slice(&data[src..src + 4]);
                }
            }
            Some((out, width, height))
        }
        1 | 3 | 5 | 7 => {
            // 90/270 (com ou sem espelhamento): buffer passa a ser height x width.
            for y in 0..height {
                for x in 0..width {
                    let src = (y * width + x) * 4;
                    let (nx, ny) = if transform == 1 || transform == 5 {
                        (height - 1 - y, x)
                    } else {
                        (y, width - 1 - x)
                    };
                    let dst = (ny * height + nx) * 4;
                    out[dst..dst + 4].copy_from_slice(&data[src..src + 4]);
                }
            }
            Some((out, height, width))
        }
        4 => {
            for y in 0..height {
                for x in 0..width {
                    let src = (y * width + x) * 4;
                    let dst = (y * width + (width - 1 - x)) * 4;
                    out[dst..dst + 4].copy_from_slice(&data[src..src + 4]);
                }
            }
            Some((out, width, height))
        }
        _ => None,
    }
}

/// Box filter: reduce do tamanho nativo da janela para o card, já em BGRA.
fn downscale(data: &[u8], sw: usize, sh: usize, dst_w: usize, dst_h: usize) -> Vec<u8> {
    let mut out = vec![0u8; dst_w * dst_h * 4];
    for dy in 0..dst_h {
        let y0 = dy * sh / dst_h;
        let y1 = (((dy + 1) * sh) / dst_h).max(y0 + 1).min(sh);
        for dx in 0..dst_w {
            let x0 = dx * sw / dst_w;
            let x1 = (((dx + 1) * sw) / dst_w).max(x0 + 1).min(sw);
            let mut acc = [0u32; 4];
            let mut count = 0u32;
            for sy in y0..y1 {
                let row = sy * sw;
                for sx in x0..x1 {
                    let index = (row + sx) * 4;
                    acc[0] += data[index] as u32;
                    acc[1] += data[index + 1] as u32;
                    acc[2] += data[index + 2] as u32;
                    acc[3] += data[index + 3] as u32;
                    count += 1;
                }
            }
            let count = count.max(1);
            let out_index = (dy * dst_w + dx) * 4;
            for channel in 0..4 {
                out[out_index + channel] = (acc[channel] / count) as u8;
            }
        }
    }
    out
}
