mod engine;
mod specs;
mod toml_edit;
mod ui;

use std::env;
use std::process;

use crate::engine::{apply_preset, apply_shader, apply_theme, dotfiles_dir};
use crate::specs::{resolve_preset, resolve_theme, PRESETS, THEMES};
use crate::ui::{launch_picker, PickerTab};

fn print_help() {
    println!(
        "soberano-theme-rs {} — Motor nativo Rust de Temas, Barras Wayle e Shaders GLSL\n\
         \n\
         Uso:\n\
           soberano-theme-rs                       Abre o Seletor Visual GTK4 (aba Temas)\n\
           soberano-theme-rs <1..23 | nome>        Aplica um dos 23 bundles completos\n\
           soberano-theme-rs preset                Abre o Seletor Visual GTK4 (aba Barras Wayle)\n\
           soberano-theme-rs preset <1..26 | nome> Aplica um dos 26 presets de barra Wayle\n\
           soberano-theme-rs shader <nome|refresh|off> Aplica/atualiza shader GLSL adaptativo\n\
           soberano-theme-rs list [presets]        Lista os 23 temas ou 26 presets\n\
           soberano-theme-rs -h, --help            Exibe esta ajuda\n\
           soberano-theme-rs -V, --version         Exibe a versão",
        env!("CARGO_PKG_VERSION")
    );
}

fn has_wayland() -> bool {
    env::var("WAYLAND_DISPLAY")
        .map(|v| !v.is_empty())
        .unwrap_or(false)
}

fn print_themes_list() {
    for t in THEMES {
        println!("{:2} — {:20} ({})", t.id, t.name, t.tagline);
    }
}

fn print_presets_list() {
    for p in PRESETS {
        println!("{:2} — {:28} ({})", p.id, p.title, p.summary);
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let Some(first) = args.first().map(String::as_str) {
        match first {
            "-h" | "--help" => {
                print_help();
                return;
            }
            "-V" | "--version" => {
                println!("soberano-theme-rs {}", env!("CARGO_PKG_VERSION"));
                return;
            }
            "list" => {
                if args.get(1).map(String::as_str) == Some("presets") {
                    print_presets_list();
                } else {
                    print_themes_list();
                }
                return;
            }
            "preset" | "--preset" => {
                if let Some(sel) = args.get(1) {
                    let Some(preset) = resolve_preset(sel) else {
                        eprintln!("Preset de barra inválido: {sel}");
                        process::exit(1);
                    };
                    if let Err(e) = apply_preset(preset, true) {
                        eprintln!("Erro ao aplicar preset {}: {e}", preset.id);
                        process::exit(1);
                    }
                } else if has_wayland() {
                    let code = launch_picker(PickerTab::Presets);
                    process::exit(code.into());
                } else {
                    print_presets_list();
                }
                return;
            }
            "shader" | "--shader" => {
                let name = args.get(1).map(String::as_str).unwrap_or("refresh");
                if let Err(e) = apply_shader(name, &dotfiles_dir()) {
                    eprintln!("Erro ao aplicar shader '{name}': {e}");
                    process::exit(1);
                }
                return;
            }
            sel => {
                let Some(theme) = resolve_theme(sel) else {
                    eprintln!("Opção de tema inválida: {sel}");
                    process::exit(1);
                };
                if let Err(e) = apply_theme(theme) {
                    eprintln!("Erro ao aplicar tema '{}': {e}", theme.name);
                    process::exit(1);
                }
                return;
            }
        }
    }

    if has_wayland() {
        let code = launch_picker(PickerTab::Themes);
        process::exit(code.into());
    } else {
        print_themes_list();
    }
}
