mod render;
mod runtime;
mod specs;
mod svg;

use std::env;
use std::fs;
use std::path::PathBuf;
use std::process;

use rayon::prelude::*;

use crate::render::generate_theme;
use crate::runtime::{apply_cursor_runtime, cache_dir, default_icons_dir};
use crate::specs::{resolve_spec, CursorSpec, THEMES};

fn print_help() {
    println!(
        "soberano-cursors-gen-rs — Gerador nativo de cursores Hyprcursor + Xcursor\n\
         Uso: soberano-cursors-gen-rs [OPÇÕES]\n\
           --theme <id|nome>   Compila o tema especificado (1..18 ou chave)\n\
           --all               Compila todos os 18 temas em paralelo\n\
           --apply             Aplica o cursor em runtime (Hyprland/GTK/gsettings)\n\
           --restore           Garante e aplica o cursor do tema salvo ativo\n\
           --size <px>         Tamanho do cursor (padrão: 24)\n\
           --dest <dir>        Diretório destino dos ícones\n\
           --force             Regenera mesmo se o carimbo existir\n\
           --quiet             Suprime saída em stdout\n\
           -h, --help          Exibe esta ajuda"
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut theme_arg: Option<String> = None;
    let mut all = false;
    let mut apply = false;
    let mut restore = false;
    let mut force = false;
    let mut quiet = false;
    let mut size_px: u32 = 24;
    let mut dest = default_icons_dir();

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "--all" => all = true,
            "--apply" => apply = true,
            "--restore" => restore = true,
            "--force" => force = true,
            "--quiet" => quiet = true,
            "--theme" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("--theme requer argumento");
                    process::exit(2);
                }
                theme_arg = Some(args[i].clone());
            }
            s if s.starts_with("--theme=") => {
                theme_arg = Some(s.trim_start_matches("--theme=").to_string());
            }
            "--size" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("--size requer valor numérico");
                    process::exit(2);
                }
                size_px = args[i].parse::<u32>().unwrap_or(24).clamp(16, 96);
            }
            "--dest" => {
                i += 1;
                if i >= args.len() {
                    eprintln!("--dest requer caminho");
                    process::exit(2);
                }
                dest = PathBuf::from(&args[i]);
            }
            other => {
                eprintln!("Opção inválida: {other}");
                process::exit(2);
            }
        }
        i += 1;
    }

    if !all && !restore && theme_arg.is_none() {
        print_help();
        process::exit(2);
    }

    if all {
        let results: Vec<Result<(String, PathBuf), String>> = THEMES
            .par_iter()
            .map(|spec| {
                generate_theme(spec, &dest, force)
                    .map(|p| (spec.key.to_string(), p))
            })
            .collect();

        for res in results {
            match res {
                Ok((k, p)) => {
                    if !quiet {
                        println!("OK {k} -> {}", p.display());
                    }
                }
                Err(e) => {
                    eprintln!("Erro gerando tema de cursor: {e}");
                    process::exit(1);
                }
            }
        }
    }

    if restore {
        let cache = cache_dir();
        let saved = fs::read_to_string(cache.join("soberano_active_theme.txt"))
            .unwrap_or_else(|_| "5".to_string());
        let spec: &'static CursorSpec =
            resolve_spec(saved.trim()).unwrap_or(&THEMES[4]);
        let sz = fs::read_to_string(cache.join("soberano_cursor_size.txt"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok())
            .map(|v| v.clamp(16, 96))
            .unwrap_or(size_px);

        let out = match generate_theme(spec, &dest, force) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("Erro ao restaurar cursor: {e}");
                process::exit(1);
            }
        };
        if let Err(e) = apply_cursor_runtime(spec, sz) {
            eprintln!("Erro ao aplicar cursor em runtime: {e}");
            process::exit(1);
        }
        if !quiet {
            println!("OK {} -> {}", spec.theme_name, out.display());
        }
    }

    if let Some(ref sel) = theme_arg {
        let spec = match resolve_spec(sel) {
            Ok(s) => s,
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        };
        let out = match generate_theme(spec, &dest, force) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("Erro ao gerar cursor {}: {e}", spec.key);
                process::exit(1);
            }
        };
        if apply {
            if let Err(e) = apply_cursor_runtime(spec, size_px) {
                eprintln!("Erro ao aplicar cursor em runtime: {e}");
                process::exit(1);
            }
        }
        if !quiet {
            println!("OK {} ({}) -> {}", spec.key, spec.theme_name, out.display());
        }
    }
}
