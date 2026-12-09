use gtk4::prelude::*;
use gtk4::{
    gdk, glib, graphene::Point, Application, Box as GtkBox, Button, CssProvider, EventControllerKey,
    GestureClick, Grid, Label, Orientation, ScrolledWindow, SearchEntry, Window,
};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
use std::cell::RefCell;
use std::fs;
use std::io::Write;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::rc::Rc;

const APP_ID: &str = "org.soberano.keybinds";

#[derive(Clone, Copy, PartialEq, Eq)]
enum CategoryId {
    Rice,
    Win,
    Ws,
    Utils,
}

impl CategoryId {
    fn key(self) -> &'static str {
        match self {
            Self::Rice => "rice",
            Self::Win => "win",
            Self::Ws => "ws",
            Self::Utils => "utils",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Rice => "󰏘  Personalização & Rice",
            Self::Win => "󰖲  Gestão de Janelas",
            Self::Ws => "󰍹  Workspaces & Monitores",
            Self::Utils => "󰈸  Utilitários & Sistema",
        }
    }

    fn css_class(self) -> &'static str {
        match self {
            Self::Rice => "cat-rice",
            Self::Win => "cat-win",
            Self::Ws => "cat-ws",
            Self::Utils => "cat-utils",
        }
    }
}

struct ShortcutDef {
    category: CategoryId,
    name: &'static str,
    desc: &'static str,
    keys: &'static [(&'static str, &'static str)],
    search_tags: &'static str,
    requires_live_wallpaper: bool,
}

const SHORTCUTS: &[ShortcutDef] = &[
    // Rice & Themes
    ShortcutDef {
        category: CategoryId::Rice,
        name: "Temas Soberano (Studio)",
        desc: "Alterna entre 23 bundles completos e 26 barras Wayle (cores, cursores, som e shader)",
        keys: &[("SUPER", "+"), ("CTRL", "+"), ("B", "")],
        search_tags: "temas bundles completos soberano studio barra layout cores wallpaper sons cursores portal baphomet chronos sonar origami tape biolum",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Rice,
        name: "Esquema de Cores Matugen",
        desc: "Troca a paleta Material You do wallpaper ativo",
        keys: &[("SUPER", "+"), ("ALT", "+"), ("B", "")],
        search_tags: "matugen cores esquema paleta material you",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Rice,
        name: "Perfis de Animação",
        desc: "Fast, Smooth, Bouncy, Cozy, Instant, Plotter, Portal, Ritual, Horology, Sonar, Origami, Tape e Biolum",
        keys: &[("SUPER", "+"), ("ALT", "+"), ("A", "")],
        search_tags: "animacoes fisica molas bounce fast smooth snappy zero plotter portal warp ritual flame horology sonar origami tape biolum",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Rice,
        name: "Shaders GLSL de Tela",
        desc: "Pós-processamento adaptativo (Vibrance, Blueprint, Portal, Baphomet, Chronos, Sonar, Origami, Tape, Biolum)",
        keys: &[("SUPER", "+"), ("ALT", "+"), ("S", "")],
        search_tags: "shaders glsl tela noturno vibrance cyberpunk bloom blueprint portal c137 baphomet sigil chronos sonar origami tape biolum",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Rice,
        name: "Menu de Wallpapers",
        desc: "Seletor visual nativo em Rust + GTK4",
        keys: &[("SUPER", "+"), ("W", "")],
        search_tags: "wallpaper papel de parede menu galeria",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Rice,
        name: "Wallpapers Animados",
        desc: "Steam Wallpaper Engine + Matugen",
        keys: &[("SUPER", "+"), ("CTRL", "+"), ("W", "")],
        search_tags: "live wallpaper animado engine steam papel de parede",
        requires_live_wallpaper: true,
    },
    ShortcutDef {
        category: CategoryId::Rice,
        name: "Wallpaper Aleatório",
        desc: "Sorteia um papel de parede com sincronia",
        keys: &[("SUPER", "+"), ("ALT", "+"), ("W", "")],
        search_tags: "wallpaper aleatorio random papel de parede",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Rice,
        name: "Configurações da Barra Wayle",
        desc: "Abre o painel de ajustes do Wayle",
        keys: &[("SUPER", "+"), ("Z", "")],
        search_tags: "wayle barra configuracoes painel settings",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Rice,
        name: "Reiniciar Barra Wayle",
        desc: "Recarrega o serviço da barra Wayle ao vivo",
        keys: &[("SUPER", "+"), ("ALT", "+"), ("R", "")],
        search_tags: "recarregar refresh interface wayle",
        requires_live_wallpaper: false,
    },
    // Window Management
    ShortcutDef {
        category: CategoryId::Win,
        name: "Fechar Janela Ativa",
        desc: "Fecha a janela atualmente em foco",
        keys: &[("SUPER", "+"), ("Q", "")],
        search_tags: "fechar janela close kill",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Win,
        name: "Matar Processo Ativo",
        desc: "Encerra à força o processo da janela em foco",
        keys: &[("SUPER", "+"), ("SHIFT", "+"), ("Q", "")],
        search_tags: "matar processo forcar encerrar kill",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Win,
        name: "Alternar Flutuante",
        desc: "Alterna entre modo mosaico e janela flutuante",
        keys: &[("SUPER", "+"), ("ESPAÇO", "")],
        search_tags: "flutuante float alternar tile tiling",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Win,
        name: "Tela Cheia Total",
        desc: "Modo tela cheia exclusiva sobre toda a tela",
        keys: &[("SUPER", "+"), ("F", "")],
        search_tags: "tela cheia fullscreen total exclusivo",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Win,
        name: "Tela Cheia Monocle",
        desc: "Expande a janela preservando a barra",
        keys: &[("SUPER", "+"), ("SHIFT", "+"), ("F", "")],
        search_tags: "tela cheia monocle barra visivel",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Win,
        name: "Alternar Divisão",
        desc: "Muda o corte de janelas (horizontal/vertical)",
        keys: &[("SUPER", "+"), ("J", "")],
        search_tags: "divisao split togglesplit direcao corte",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Win,
        name: "Ciclar Janelas",
        desc: "Troca o foco para a próxima janela aberta",
        keys: &[("ALT", "+"), ("TAB", "")],
        search_tags: "alternar janelas ciclar switch tab",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Win,
        name: "Próximo Workspace Ocupado",
        desc: "Cicla apenas entre workspaces com janelas abertas",
        keys: &[("SUPER", "+"), ("TAB", "")],
        search_tags: "workspace ocupado proximo ciclar tab",
        requires_live_wallpaper: false,
    },
    // Workspaces & Monitors
    ShortcutDef {
        category: CategoryId::Ws,
        name: "Ir para Workspace",
        desc: "Foca imediatamente nas áreas de 1 a 10",
        keys: &[("SUPER", "+"), ("1..0", "")],
        search_tags: "workspace area de trabalho navegar 1 2 3 4 5 6 7 8 9 10",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Ws,
        name: "Mover p/ Workspace",
        desc: "Envia a janela ativa para a área 1 a 10",
        keys: &[("SUPER", "+"), ("SHIFT", "+"), ("1..0", "")],
        search_tags: "mover janela workspace 1 2 3 4 5 6 7 8 9 10",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Ws,
        name: "Mover Silencioso",
        desc: "Envia a janela sem mudar o seu foco",
        keys: &[("SUPER", "+"), ("S+A", "+"), ("1..0", "")],
        search_tags: "mover silencioso workspace follow false",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Ws,
        name: "Gerenciador de Monitores",
        desc: "Resolução, taxa de atualização (Hz), VRR e escala",
        keys: &[("SUPER", "+"), ("M", "")],
        search_tags: "monitores resolucao taxa hz vrr display picker",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Ws,
        name: "Mover Janela p/ Monitor",
        desc: "Envia a janela ativa para o monitor vizinho",
        keys: &[("SUPER", "+"), ("SHIFT", "+"), ("SCROLL", "")],
        search_tags: "mover janela monitor tela mouse",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Ws,
        name: "Scratchpad Especial",
        desc: "Alterna exibição do workspace oculto",
        keys: &[("SUPER", "+"), ("S", "")],
        search_tags: "scratchpad especial notas",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Ws,
        name: "Enviar p/ Scratchpad",
        desc: "Guarda a janela no workspace especial",
        keys: &[("SUPER", "+"), ("CTRL", "+"), ("S", "")],
        search_tags: "enviar scratchpad especial",
        requires_live_wallpaper: false,
    },
    // Utilities & System
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Lançador de Apps",
        desc: "Busca e inicializa aplicativos via Fuzzel",
        keys: &[("SUPER", "+"), ("D", "")],
        search_tags: "lancador apps launcher fuzzel dmenu buscar programas",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Terminal Principal",
        desc: "Abre o emulador Kitty",
        keys: &[("SUPER", "+"), ("ENTER", "")],
        search_tags: "terminal kitty console",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Gerenciador de Arquivos",
        desc: "Abre o explorador de pastas",
        keys: &[("SUPER", "+"), ("E", "")],
        search_tags: "gerenciador arquivos dolphin thunar nautilus",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Área de Transferência",
        desc: "Histórico completo de textos copiados",
        keys: &[("SUPER", "+"), ("V", "")],
        search_tags: "clipboard area transferencia historico copiar colar",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Visão Geral (Overview)",
        desc: "Grade nativa de workspaces e janelas ativas",
        keys: &[("SUPER", "+"), ("A", "")],
        search_tags: "visao geral overview expose janelas",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Perfis de Energia",
        desc: "Eco, Balanced, Compute e Game (P/E cores)",
        keys: &[("SUPER", "+"), ("SHIFT", "+"), ("P", "")],
        search_tags: "perfis energia cpu eco balanced compute game power",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Sons Interativos",
        desc: "Menu de volume, mute e teste dos sons do tema",
        keys: &[("SUPER", "+"), ("ALT", "+"), ("M", "")],
        search_tags: "sons interativos audio volume tema mute",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Captura de Região (Swappy)",
        desc: "Selecione uma área e abra o editor Swappy",
        keys: &[("SUPER", "+"), ("SHIFT", "+"), ("S", "/"), ("PRINT", "")],
        search_tags: "screenshot captura tela regiao grim swappy 60",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Captura Tela Inteira (Swappy)",
        desc: "Captura a tela inteira e abre no editor",
        keys: &[("SUPER", "+"), ("PRINT", "")],
        search_tags: "screenshot tela inteira full captura swappy",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Modo Gamer",
        desc: "Desativa blur e animações para máximo FPS",
        keys: &[("SUPER", "+"), ("G", "")],
        search_tags: "gamer modo fps jogos desativar efeitos",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Bloquear Sessão",
        desc: "Bloqueia a tela imediatamente",
        keys: &[("SUPER", "+"), ("L", "")],
        search_tags: "bloquear sessao lock tela loginctl",
        requires_live_wallpaper: false,
    },
    ShortcutDef {
        category: CategoryId::Utils,
        name: "Sair do Hyprland",
        desc: "Encerra a sessão gráfica atual",
        keys: &[("CTRL", "+"), ("ALT", "+"), ("DEL", "")],
        search_tags: "sair sessao logout hyprland encerrar",
        requires_live_wallpaper: false,
    },
];

fn socket_path() -> PathBuf {
    let dir = std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| "/tmp".to_string());
    PathBuf::from(dir).join("soberano_keybinds_hud.sock")
}

fn has_in_path(bin: &str) -> bool {
    let Some(paths) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&paths).any(|dir| {
        let p = dir.join(bin);
        p.is_file()
    })
}

fn load_matugen_css() -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".to_string());
    let gtk_colors = Path::new(&home).join(".config/gtk-4.0/colors.css");
    if let Ok(content) = fs::read_to_string(&gtk_colors) {
        if !content.trim().is_empty() {
            return content;
        }
    }

    // Fallback to Hyprland dynamic lua tokens if GTK colors.css is absent
    let lua_colors = Path::new(&home).join("dotfiles/config/hypr/config/colors_dynamic.lua");
    let mut accent = "#96cdf8".to_string();
    let mut bg = "#101417".to_string();
    if let Ok(lua) = fs::read_to_string(lua_colors) {
        for line in lua.lines() {
            if line.contains("DYNAMIC_ACTIVE_1") {
                if let Some(hex) = extract_rgba_hex(line) {
                    accent = hex;
                }
            } else if line.contains("DYNAMIC_SURFACE") {
                if let Some(hex) = extract_rgba_hex(line) {
                    bg = hex;
                }
            }
        }
    }

    format!(
        "@define-color accent_color {accent};\n\
         @define-color accent_fg_color {bg};\n\
         @define-color window_bg_color {bg};\n\
         @define-color window_fg_color #e0e3e8;\n\
         @define-color card_bg_color #24292e;\n\
         @define-color headerbar_bg_color #1b2024;\n\
         @define-color destructive_color #ffb4ab;\n"
    )
}

fn extract_rgba_hex(line: &str) -> Option<String> {
    let start = line.find("rgba(")? + 5;
    let rest = &line[start..];
    let end = rest.find(')')?;
    let hex: String = rest[..end].chars().take(6).collect();
    if hex.len() == 6 && hex.chars().all(|c| c.is_ascii_hexdigit()) {
        Some(format!("#{hex}"))
    } else {
        None
    }
}

fn build_css() -> String {
    let colors = load_matugen_css();
    let st = soberano_theme_style::ThemeUiStyle::active();
    let shell_bg = st.shell_bg_css("@window_bg_color");
    let shell_border = st.shell_border_css("@accent_color", "@window_fg_color");
    let texture = st.texture_css(".hud-shell", ".cat-card");
    let entry_sb = st.entry_and_scrollbar_css("@accent_color", "@window_fg_color");
    let keycap_r = st.pill_radius.min(6);
    format!(
        "{colors}
        window {{
            background-color: transparent;
        }}
        .hud-backdrop {{
            background-color: rgba(6, 8, 12, 0.42);
        }}
        .hud-shell {{
            background-color: {shell_bg};
            border: {shell_bw}px solid {shell_border};
            border-radius: {shell_radius}px;
            padding: 22px 26px;
            box-shadow: 0 22px 54px rgba(0, 0, 0, 0.55);
            font-family: {font_family};
        }}
        .hud-header {{
            padding-bottom: 12px;
            margin-bottom: 14px;
            border-bottom: 1px solid alpha(@window_fg_color, 0.10);
        }}
        .hud-title {{
            font-size: 20px;
            font-weight: 800;
            color: @accent_color;
            text-transform: {title_transform};
            letter-spacing: {letter_spacing};
        }}
        .hud-subtitle {{
            font-size: 12px;
            color: alpha(@window_fg_color, 0.65);
            margin-top: 2px;
        }}
        button.hud-close-btn, .hud-close-btn {{
            background-image: none;
            background-color: alpha(@destructive_color, 0.16);
            border: 1px solid alpha(@destructive_color, 0.45);
            color: @destructive_color;
            font-size: 12px;
            font-weight: 700;
            padding: 6px 14px;
            border-radius: {control_radius}px;
            box-shadow: none;
        }}
        button.hud-close-btn:hover, .hud-close-btn:hover {{
            background-image: none;
            background-color: @destructive_color;
            color: @window_bg_color;
        }}
        entry.hud-search, .hud-search {{
            background-image: none;
            background-color: alpha(@card_bg_color, 0.85);
            border: 1px solid alpha(@window_fg_color, 0.14);
            border-radius: {card_radius}px;
            padding: 6px 12px;
            color: @window_fg_color;
            caret-color: @accent_color;
            font-size: 13px;
            min-height: 36px;
            box-shadow: none;
            outline-style: none;
            outline-width: 0px;
            outline-color: transparent;
        }}
        entry.hud-search:focus-within, .hud-search:focus-within {{
            border-color: @accent_color;
            box-shadow: inset 0 0 0 1px alpha(@accent_color, 0.30);
            outline-style: none;
            outline-width: 0px;
            outline-color: transparent;
        }}
        entry.hud-search > text > selection, .hud-search > text > selection {{
            background-color: alpha(@accent_color, 0.35);
            color: @window_fg_color;
        }}
        button.hud-tab, .hud-tab {{
            background-image: none;
            background-color: alpha(@card_bg_color, 0.82);
            border: 1px solid alpha(@window_fg_color, 0.12);
            color: alpha(@window_fg_color, 0.72);
            font-size: 12px;
            font-weight: 600;
            padding: 7px 12px;
            border-radius: {control_radius}px;
            box-shadow: none;
        }}
        button.hud-tab:hover, .hud-tab:hover {{
            color: @window_fg_color;
            border-color: @accent_color;
        }}
        button.hud-tab.active, .hud-tab.active {{
            background-image: none;
            background-color: @accent_color;
            color: @accent_fg_color;
            border-color: @accent_color;
            font-weight: 700;
        }}
        .cat-card {{
            background-color: alpha(@card_bg_color, 0.56);
            border: 1px solid alpha(@window_fg_color, 0.10);
            border-radius: {card_radius}px;
            padding: 14px;
        }}
        .cat-title {{
            font-size: 13.5px;
            font-weight: 800;
            padding-bottom: 8px;
            margin-bottom: 6px;
            border-bottom: 1px solid alpha(@window_fg_color, 0.10);
            text-transform: {title_transform};
            letter-spacing: {letter_spacing};
        }}
        .cat-rice .cat-title {{ color: @accent_color; }}
        .cat-win .cat-title {{ color: @accent_color; }}
        .cat-ws .cat-title {{ color: @accent_color; }}
        .cat-utils .cat-title {{ color: @accent_color; }}
        .shortcut-row {{
            padding: 6px 8px;
            border-radius: {thumb_radius}px;
        }}
        .shortcut-row:hover {{
            background-color: alpha(@window_fg_color, 0.06);
        }}
        .shortcut-name {{
            font-size: 13px;
            font-weight: 700;
            color: @window_fg_color;
        }}
        .shortcut-desc {{
            font-size: 11px;
            color: alpha(@window_fg_color, 0.65);
        }}
        .key-cap {{
            background-color: alpha(@headerbar_bg_color, 0.95);
            border: 1px solid alpha(@accent_color, 0.45);
            border-bottom: 2px solid rgba(0, 0, 0, 0.45);
            border-radius: {keycap_r}px;
            padding: 2px 7px;
            font-family: 'MesloLGS Nerd Font', 'JetBrainsMono Nerd Font', monospace;
            font-size: 11px;
            font-weight: 700;
            color: @accent_color;
        }}
        .key-sep {{
            color: alpha(@window_fg_color, 0.45);
            font-size: 11px;
            font-weight: 700;
            margin: 0 2px;
        }}
        .empty-state {{
            font-size: 14px;
            font-weight: 600;
            color: alpha(@window_fg_color, 0.6);
            padding: 36px;
        }}
        {texture}
        {entry_sb}
        ",
        shell_bw = st.shell_bw,
        shell_radius = st.shell_radius,
        font_family = st.font_family,
        title_transform = st.title_transform,
        letter_spacing = st.letter_spacing,
        control_radius = st.control_radius,
        card_radius = st.card_radius,
        thumb_radius = st.thumb_radius,
    )
}

struct RowWidget {
    search_blob: String,
    widget: GtkBox,
}

struct CategoryCardWidget {
    category: CategoryId,
    card: GtkBox,
    rows: Vec<RowWidget>,
}

fn create_key_combo_widget(keys: &[(&str, &str)]) -> GtkBox {
    let combo = GtkBox::new(Orientation::Horizontal, 2);
    combo.set_valign(gtk4::Align::Center);
    for &(cap, sep) in keys {
        let lbl = Label::new(Some(cap));
        lbl.add_css_class("key-cap");
        combo.append(&lbl);
        if !sep.is_empty() {
            let plus = Label::new(Some(sep));
            plus.add_css_class("key-sep");
            combo.append(&plus);
        }
    }
    combo
}

fn build_ui(app: &Application, sock_path: PathBuf) {
    if let Some(settings) = gtk4::Settings::default() {
        settings.set_gtk_application_prefer_dark_theme(true);
    }
    let provider = CssProvider::new();
    provider.load_from_string(&build_css());
    if let Some(display) = gdk::Display::default() {
        gtk4::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk4::STYLE_PROVIDER_PRIORITY_USER,
        );
    }

    let window = Window::builder()
        .application(app)
        .title("Atalhos do Sistema — Soberano")
        .build();
    window.init_layer_shell();
    window.set_layer(Layer::Overlay);
    window.set_keyboard_mode(KeyboardMode::Exclusive);
    window.set_exclusive_zone(-1);
    window.set_namespace(Some("soberano-keybinds"));
    for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
        window.set_anchor(edge, true);
    }

    let close_window = {
        let app_clone = app.clone();
        let sock_clone = sock_path.clone();
        Rc::new(move || {
            let _ = fs::remove_file(&sock_clone);
            app_clone.quit();
        })
    };

    // Fullscreen transparent backdrop so click-outside closes cleanly
    let backdrop = GtkBox::new(Orientation::Vertical, 0);
    backdrop.add_css_class("hud-backdrop");
    backdrop.set_hexpand(true);
    backdrop.set_vexpand(true);

    // Centered floating HUD shell
    let shell = GtkBox::new(Orientation::Vertical, 0);
    shell.add_css_class("hud-shell");
    shell.set_size_request(1100, 760);
    shell.set_halign(gtk4::Align::Center);
    shell.set_valign(gtk4::Align::Center);

    // Header
    let header = GtkBox::new(Orientation::Horizontal, 12);
    header.add_css_class("hud-header");

    let header_info = GtkBox::new(Orientation::Vertical, 2);
    header_info.set_hexpand(true);

    let title = Label::new(Some("󰌌  Atalhos do Sistema — Soberano"));
    title.add_css_class("hud-title");
    title.set_halign(gtk4::Align::Start);

    let subtitle = Label::new(Some("Pressione ESC ou clique fora/em Fechar para sair • Pesquisa em tempo real"));
    subtitle.add_css_class("hud-subtitle");
    subtitle.set_halign(gtk4::Align::Start);

    header_info.append(&title);
    header_info.append(&subtitle);

    let close_btn = Button::with_label("✕ Fechar");
    close_btn.add_css_class("hud-close-btn");
    close_btn.set_valign(gtk4::Align::Center);
    {
        let cw = Rc::clone(&close_window);
        close_btn.connect_clicked(move |_| cw());
    }

    header.append(&header_info);
    header.append(&close_btn);
    shell.append(&header);

    // Controls Bar (Search + Category Tabs)
    let controls = GtkBox::new(Orientation::Horizontal, 12);
    controls.set_margin_bottom(14);

    let search = SearchEntry::new();
    search.add_css_class("hud-search");
    search.set_hexpand(true);
    search.set_placeholder_text(Some(
        "Filtrar atalhos (ex: barra, layout, anim, tela cheia, workspace, print)...",
    ));

    let tabs_box = GtkBox::new(Orientation::Horizontal, 6);
    let active_cat: Rc<RefCell<Option<CategoryId>>> = Rc::new(RefCell::new(None));

    let tab_specs: &[(&str, Option<CategoryId>)] = &[
        ("Todos", None),
        ("󰏘 Rice", Some(CategoryId::Rice)),
        ("󰖲 Janelas", Some(CategoryId::Win)),
        ("󰍹 Workspaces", Some(CategoryId::Ws)),
        ("󰈸 Utilitários", Some(CategoryId::Utils)),
    ];

    type TabButtonList = Rc<RefCell<Vec<(Button, Option<CategoryId>)>>>;
    let tab_buttons: TabButtonList = Rc::new(RefCell::new(Vec::new()));

    for &(label, cat) in tab_specs {
        let btn = Button::with_label(label);
        btn.add_css_class("hud-tab");
        if cat.is_none() {
            btn.add_css_class("active");
        }
        tabs_box.append(&btn);
        tab_buttons.borrow_mut().push((btn, cat));
    }

    controls.append(&search);
    controls.append(&tabs_box);
    shell.append(&controls);

    // Scrollable 2-column category grid
    let scroll = ScrolledWindow::new();
    scroll.set_vexpand(true);
    scroll.set_hexpand(true);
    scroll.set_policy(gtk4::PolicyType::Never, gtk4::PolicyType::Automatic);

    let grid = Grid::new();
    grid.set_column_spacing(14);
    grid.set_row_spacing(14);
    grid.set_column_homogeneous(true);
    grid.set_hexpand(true);

    let has_live = has_in_path("linux-wallpaperengine");
    let mut card_widgets: Vec<CategoryCardWidget> = Vec::new();

    for cat in [
        CategoryId::Rice,
        CategoryId::Win,
        CategoryId::Ws,
        CategoryId::Utils,
    ] {
        let card = GtkBox::new(Orientation::Vertical, 6);
        card.add_css_class("cat-card");
        card.add_css_class(cat.css_class());
        card.set_valign(gtk4::Align::Start);

        let cat_title = Label::new(Some(cat.title()));
        cat_title.add_css_class("cat-title");
        cat_title.set_halign(gtk4::Align::Start);
        card.append(&cat_title);

        let mut rows_vec = Vec::new();
        for def in SHORTCUTS.iter().filter(|s| s.category == cat) {
            if def.requires_live_wallpaper && !has_live {
                continue;
            }
            let row = GtkBox::new(Orientation::Horizontal, 10);
            row.add_css_class("shortcut-row");

            let info = GtkBox::new(Orientation::Vertical, 2);
            info.set_hexpand(true);

            let name_lbl = Label::new(Some(def.name));
            name_lbl.add_css_class("shortcut-name");
            name_lbl.set_halign(gtk4::Align::Start);
            name_lbl.set_wrap(true);

            let desc_lbl = Label::new(Some(def.desc));
            desc_lbl.add_css_class("shortcut-desc");
            desc_lbl.set_halign(gtk4::Align::Start);
            desc_lbl.set_wrap(true);

            info.append(&name_lbl);
            info.append(&desc_lbl);

            let combo = create_key_combo_widget(def.keys);
            row.append(&info);
            row.append(&combo);
            card.append(&row);

            let key_text: String = def
                .keys
                .iter()
                .map(|(k, sep)| format!("{k}{sep}"))
                .collect::<Vec<_>>()
                .join(" ");
            let search_blob = format!(
                "{} {} {} {} {}",
                def.name, def.desc, key_text, def.search_tags, cat.key()
            )
            .to_lowercase();

            rows_vec.push(RowWidget {
                search_blob,
                widget: row,
            });
        }

        card_widgets.push(CategoryCardWidget {
            category: cat,
            card,
            rows: rows_vec,
        });
    }

    let card_widgets = Rc::new(card_widgets);

    let empty_lbl = Label::new(Some("Nenhum atalho encontrado para o filtro atual."));
    empty_lbl.add_css_class("empty-state");
    empty_lbl.set_visible(false);

    let grid_holder = GtkBox::new(Orientation::Vertical, 0);
    grid_holder.append(&grid);
    grid_holder.append(&empty_lbl);
    scroll.set_child(Some(&grid_holder));
    shell.append(&scroll);

    let apply_filter = {
        let grid = grid.clone();
        let cards = Rc::clone(&card_widgets);
        let active_cat = Rc::clone(&active_cat);
        let search = search.clone();
        let empty_lbl = empty_lbl.clone();

        Rc::new(move || {
            let query = search.text().trim().to_lowercase();
            let filter_cat = *active_cat.borrow();

            // Clear current grid slots before re-packing visible cards
            while let Some(child) = grid.first_child() {
                grid.remove(&child);
            }

            let mut visible_idx = 0i32;
            for cw in cards.iter() {
                let cat_match = filter_cat.is_none_or(|c| c == cw.category);
                if !cat_match {
                    continue;
                }

                let mut visible_rows = 0usize;
                for rw in &cw.rows {
                    let show = query.is_empty() || rw.search_blob.contains(&query);
                    rw.widget.set_visible(show);
                    if show {
                        visible_rows += 1;
                    }
                }

                if visible_rows > 0 {
                    let col = if filter_cat.is_some() { 0 } else { visible_idx % 2 };
                    let row = if filter_cat.is_some() { 0 } else { visible_idx / 2 };
                    let width = if filter_cat.is_some() { 2 } else { 1 };
                    grid.attach(&cw.card, col, row, width, 1);
                    visible_idx += 1;
                }
            }

            empty_lbl.set_visible(visible_idx == 0);
        })
    };

    // Wire tabs
    for (btn, cat) in tab_buttons.borrow().iter() {
        let btn_cat = *cat;
        let tab_buttons = Rc::clone(&tab_buttons);
        let active_cat = Rc::clone(&active_cat);
        let apply = Rc::clone(&apply_filter);
        btn.connect_clicked(move |_| {
            *active_cat.borrow_mut() = btn_cat;
            for (b, c) in tab_buttons.borrow().iter() {
                if *c == btn_cat {
                    b.add_css_class("active");
                } else {
                    b.remove_css_class("active");
                }
            }
            apply();
        });
    }

    // Wire search
    {
        let apply = Rc::clone(&apply_filter);
        search.connect_search_changed(move |_| {
            apply();
        });
    }

    apply_filter();

    // Esc key dismisses HUD
    let key_ctrl = EventControllerKey::new();
    {
        let cw = Rc::clone(&close_window);
        key_ctrl.connect_key_pressed(move |_, key, _, _| {
            if key == gdk::Key::Escape {
                cw();
                return glib::Propagation::Stop;
            }
            glib::Propagation::Proceed
        });
    }
    window.add_controller(key_ctrl);

    // Click outside centered shell dismisses HUD
    let click_ctrl = GestureClick::new();
    {
        let cw = Rc::clone(&close_window);
        let shell_ref = shell.clone();
        let backdrop_ref = backdrop.clone();
        click_ctrl.connect_pressed(move |_, _, x, y| {
            if let Some(bounds) = shell_ref.compute_bounds(&backdrop_ref) {
                if !bounds.contains_point(&Point::new(x as f32, y as f32)) {
                    cw();
                }
            }
        });
    }
    backdrop.add_controller(click_ctrl);

    backdrop.append(&shell);
    window.set_child(Some(&backdrop));

    // Watch toggle socket in background thread
    if let Ok(listener) = UnixListener::bind(&sock_path) {
        let sock_clone = sock_path.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                if stream.is_ok() {
                    let sock_main = sock_clone.clone();
                    glib::MainContext::default().invoke(move || {
                        let _ = fs::remove_file(&sock_main);
                        if let Some(app_main) = gtk4::gio::Application::default() {
                            app_main.quit();
                        }
                    });
                    break;
                }
            }
        });
    }

    window.present();
    search.grab_focus();
}

fn main() -> glib::ExitCode {
    if std::env::args().any(|a| a == "--help" || a == "-h") {
        println!("soberano-keybinds-rs — Native GTK4 Keybindings HUD for Soberano (Desktop Wayland em Rust)");
        println!("Usage: soberano-keybinds-rs [--help|--version]");
        return glib::ExitCode::SUCCESS;
    }
    if std::env::args().any(|a| a == "--version" || a == "-V") {
        println!("soberano-keybinds-rs {}", env!("CARGO_PKG_VERSION"));
        return glib::ExitCode::SUCCESS;
    }

    if std::env::var_os("GTK_A11Y").is_none() {
        std::env::set_var("GTK_A11Y", "none");
    }

    let sock_path = socket_path();
    if let Ok(mut stream) = UnixStream::connect(&sock_path) {
        let _ = stream.write_all(b"toggle\n");
        return glib::ExitCode::SUCCESS;
    }
    let _ = fs::remove_file(&sock_path);

    let app = Application::builder().application_id(APP_ID).build();
    let sock_for_ui = sock_path.clone();
    app.connect_activate(move |app| {
        build_ui(app, sock_for_ui.clone());
    });
    let code = app.run();
    let _ = fs::remove_file(&sock_path);
    code
}
