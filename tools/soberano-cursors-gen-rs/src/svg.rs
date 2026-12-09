use crate::specs::{CursorSpec, PointerStyle};

fn wrap_svg(body: &str) -> String {
    format!(
        "<svg width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" xmlns=\"http://www.w3.org/2000/svg\">\n{body}\n</svg>\n"
    )
}

fn pointer_geometry(spec: &CursorSpec, mirror_x: bool) -> (String, String) {
    let st = spec.stroke;
    let fl = spec.fill;
    let f2 = spec.fill2;
    let ac = spec.accent;
    let a2 = spec.accent2;
    let sh_c = spec.shadow_tint;

    let (sh, fg) = match spec.pointer_style {
        PointerStyle::Retro => {
            let outline = "M3 2 H5 V3 H6 V4 H7 V5 H8 V6 H9 V7 H10 V8 H11 V9 H12 V10 H13 V11 H14 V12 H15 V13 H16 V15 H11 V17 H12 V19 H13 V21 H10 V19 H9 V17 H8 V15 H6 V16 H5 V17 H3 Z";
            (
                format!(r#"<path d="{outline}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{outline}" fill="{fl}" stroke="{st}" stroke-width="1.35" shape-rendering="crispEdges"/><rect x="5" y="6" width="2" height="6" fill="{ac}" opacity="0.45"/><rect x="9" y="13" width="2" height="2" fill="{a2}"/>"#
                ),
            )
        }
        PointerStyle::Cyber => {
            let base = "M3.5 2.5 L18.2 12.2 L12.6 13.0 L15.8 19.6 L13.1 21.0 L9.8 14.3 L5.6 17.8 L3.5 16.0 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="miter"/><path d="M4.8 4.4 L10.2 13.6 L6.0 16.4 L4.8 15.4 Z" fill="{f2}"/><path d="M12.2 13.8 L15.2 19.6 L13.6 20.4 L10.9 14.9" fill="none" stroke="{ac}" stroke-width="1.3"/><circle cx="5.2" cy="5.0" r="0.9" fill="{a2}"/>"#
                ),
            )
        }
        PointerStyle::Rog => {
            let base = "M3.5 2.5 L18.5 11.4 L12.4 12.6 L16.2 19.8 L13.2 21.1 L9.7 14.0 L5.8 17.6 L4.6 14.2 L3.5 13.0 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.55" stroke-linejoin="miter"/><path d="M5.2 4.8 L15.4 11.0 L11.4 11.8 L8.9 9.2 Z" fill="{f2}"/><path d="M4.8 9.0 L10.8 12.4 L8.8 13.8" fill="none" stroke="{ac}" stroke-width="1.2" stroke-linecap="square"/>"#
                ),
            )
        }
        PointerStyle::Stealth => {
            let base = "M3.5 2.5 L18.4 12.5 L11.8 13.2 L14.8 19.8 L12.3 20.8 L9.3 14.1 L5.4 18.4 L4.5 13.2 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.35" stroke-linejoin="miter"/><path d="M4.2 3.8 L10.2 12.8" stroke="{ac}" stroke-width="1.0"/><path d="M5.0 5.0 L15.6 12.0 L11.2 12.4 Z" fill="{f2}"/>"#
                ),
            )
        }
        PointerStyle::Blueprint => {
            let base = "M3.5 2.5 L17.8 12.2 L12.0 13.0 L15.2 19.7 L12.6 20.9 L9.4 14.2 L5.2 17.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.45" stroke-linejoin="miter"/><path d="M4.2 3.8 L9.8 12.8 L6.2 15.8 Z" fill="{f2}"/><path d="M1.4 2.5 H2.5 M3.5 0.7 V1.6 M8.8 7.6 A4.2 4.2 0 0 1 5.6 10.6" fill="none" stroke="{ac}" stroke-width="1.1" stroke-linecap="round"/>"#
                ),
            )
        }
        PointerStyle::Portal => {
            // Portal-Gun emitter nozzle: curved plasma barrel, 3 emitter prongs, swirling green/cyan core
            let base = "M3.4 2.4 C9.6 3.8 16.0 7.4 19.0 11.4 L13.4 12.2 L16.2 19.2 L13.5 20.6 L10.3 13.7 L5.8 17.8 C4.0 13.2 3.2 7.8 3.4 2.4 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.45" stroke-linejoin="round"/><path d="M4.6 4.0 C9.6 5.2 14.0 8.0 16.4 11.0 L11.4 11.6 L6.0 15.6 C4.8 11.8 4.4 8.0 4.6 4.0 Z" fill="{f2}"/><path d="M5.4 3.2 L7.6 5.2 M3.8 5.2 L5.8 6.8" stroke="{a2}" stroke-width="1.15" stroke-linecap="round"/><circle cx="9.6" cy="9.9" r="2.7" fill="{fl}" stroke="{ac}" stroke-width="1.05"/><path d="M8.0 9.6 A1.8 1.8 0 1 1 10.6 11.3" fill="none" stroke="{a2}" stroke-width="1.1" stroke-linecap="round"/><circle cx="9.6" cy="9.9" r="0.95" fill="{ac}"/>"#
                ),
            )
        }
        PointerStyle::Baphomet => {
            // Occult Obsidian Athame Dagger: slender sharp double-edged blade, brass crossguard & crimson fuller
            let base = "M3.5 2.5 L15.2 10.2 L16.9 9.4 L17.6 10.5 L13.4 13.4 L16.6 19.6 L14.4 20.9 L10.9 14.8 L6.4 17.6 L5.6 16.4 L7.2 14.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.4" stroke-linejoin="miter"/><path d="M4.4 3.4 L13.8 10.4 L10.2 12.8 L6.2 15.0 Z" fill="{f2}"/><path d="M5.2 4.1 L11.4 11.4" stroke="{ac}" stroke-width="1.15" stroke-linecap="round"/><path d="M7.2 14.6 L15.4 9.9" stroke="{a2}" stroke-width="1.45" stroke-linecap="square"/><circle cx="15.0" cy="19.6" r="1.25" fill="{ac}"/>"#
                ),
            )
        }
        PointerStyle::Chronos => {
            // Breguet Horology Watch-Hand: tapered cathedral needle + pierced open moon ring & sapphire pivot jewel
            let base = "M3.5 2.5 L17.8 11.8 L12.4 12.6 L15.6 19.6 L13.2 20.9 L9.8 14.0 L5.4 17.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.45" stroke-linejoin="round"/><path d="M4.6 3.8 L15.6 11.1 L10.6 11.9 Z" fill="{f2}"/><circle cx="8.8" cy="9.6" r="2.35" fill="{fl}" stroke="{ac}" stroke-width="1.15"/><circle cx="8.8" cy="9.6" r="0.85" fill="{a2}"/><path d="M10.4 13.4 L14.2 19.6" stroke="{ac}" stroke-width="1.05" stroke-linecap="round"/>"#
                ),
            )
        }
        PointerStyle::Sonar => {
            // Tactical Split-Reticle Bearing Pointer: notched chevron arrow + phosphor range arc
            let base = "M3.5 2.5 L18.6 11.6 L13.0 12.6 L15.8 19.6 L13.3 20.8 L10.2 13.8 L5.6 17.4 L4.4 13.0 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.45" stroke-linejoin="miter"/><path d="M4.8 4.0 L15.8 10.8 L11.4 11.6 Z" fill="{f2}"/><path d="M7.2 11.4 A3.8 3.8 0 0 1 11.2 7.6" fill="none" stroke="{ac}" stroke-width="1.15" stroke-linecap="round"/><path d="M9.0 8.2 V11.4 M7.4 9.8 H10.6" stroke="{a2}" stroke-width="0.95"/>"#
                ),
            )
        }
        PointerStyle::Origami => {
            // Sculpted Folded Paper Dart: sharp twin asymmetric folded facets with spine crease highlight
            let base = "M3.5 2.5 L18.4 12.2 L11.6 13.1 L14.8 20.0 L12.0 21.0 L8.8 14.0 L4.6 18.2 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.4" stroke-linejoin="miter"/><path d="M3.9 3.0 L17.4 12.0 L10.4 12.8 Z" fill="{f2}"/><path d="M3.9 3.0 L10.4 12.8 L5.2 17.2 Z" fill="{ac}" opacity="0.28"/><path d="M3.9 3.0 L10.4 12.8 L13.4 20.2" fill="none" stroke="{a2}" stroke-width="1.05" stroke-linejoin="miter"/>"#
                ),
            )
        }
        PointerStyle::Tape => {
            // Magnetic Mastering Tape-Head Pointer: chamfered deck wedge + dual VU track stripes & capstan dot
            let base = "M3.5 2.5 L18.2 11.4 L16.2 13.2 L12.4 13.0 L15.4 19.6 L12.8 20.9 L9.6 14.1 L5.4 17.6 L3.5 15.2 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="miter"/><path d="M4.8 4.2 L15.8 11.0 L11.2 12.0 L4.8 14.4 Z" fill="{f2}"/><path d="M6.4 7.0 L12.2 10.6 M5.6 9.4 L10.6 12.2" stroke="{ac}" stroke-width="1.2" stroke-linecap="square"/><circle cx="13.8" cy="18.8" r="1.1" fill="{a2}"/>"#
                ),
            )
        }
        PointerStyle::Biolum => {
            // Abyssal Bioluminescent Teardrop Nautilus: organic curved membrane + luminous inner nucleus
            let base = "M3.5 2.5 C9.4 4.2 15.8 8.4 18.2 12.4 C15.0 13.2 12.8 13.1 11.6 13.5 L14.6 19.8 C13.8 20.9 12.4 21.1 11.6 20.3 L8.8 14.2 C6.6 15.6 5.2 17.2 4.3 18.5 C3.1 13.0 3.0 7.4 3.5 2.5 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<defs><linearGradient id="bioPtr" x1="3" y1="2" x2="17" y2="20" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="{a2}"/><stop offset="55%" stop-color="{st}"/><stop offset="100%" stop-color="{ac}"/></linearGradient></defs><path d="{base}" fill="{fl}" stroke="url(#bioPtr)" stroke-width="1.6" stroke-linejoin="round"/><path d="M4.8 4.4 C9.0 5.8 13.4 8.8 15.4 11.6 C12.6 12.2 9.4 12.4 6.2 14.8 C4.6 11.2 4.4 7.6 4.8 4.4 Z" fill="{f2}"/><circle cx="9.2" cy="10.4" r="2.1" fill="{ac}" opacity="0.38"/><circle cx="9.2" cy="10.4" r="1.05" fill="{a2}"/>"#
                ),
            )
        }
        PointerStyle::Swiss => {
            let base = "M3.5 2.5 L18.2 12.4 L11.8 13.0 L15.0 19.8 L12.4 20.9 L9.2 14.1 L4.9 17.9 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.65" stroke-linejoin="miter"/><circle cx="8.2" cy="10.8" r="1.75" fill="{ac}"/>"#
                ),
            )
        }
        PointerStyle::Zen => {
            let base = "M3.5 2.5 C7.5 4.2 14.5 9.2 17.6 12.2 C14.6 13.0 12.4 13.0 11.4 13.4 L14.6 19.8 L12.1 21.0 L8.9 14.4 C6.8 15.6 5.2 17.4 4.2 18.6 C3.6 13.2 3.4 7.0 3.5 2.5 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="round"/><path d="M4.4 4.0 L8.5 11.0" stroke="{a2}" stroke-width="0.95" stroke-linecap="round"/><circle cx="9.2" cy="11.6" r="1.45" fill="{ac}"/>"#
                ),
            )
        }
        PointerStyle::Leaf => {
            let base = "M3.5 2.5 C9.2 4.0 15.2 8.2 18.0 12.5 C14.4 12.8 12.6 13.0 11.4 13.4 L14.4 19.8 L12.0 21.0 L8.9 14.3 C6.7 15.8 5.2 17.2 4.3 18.4 C3.2 12.8 3.2 7.4 3.5 2.5 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.55" stroke-linejoin="round"/><path d="M4.8 4.8 Q8.2 9.2 9.4 12.4" fill="none" stroke="{ac}" stroke-width="1.15" stroke-linecap="round"/>"#
                ),
            )
        }
        PointerStyle::Sakura => {
            let base = "M3.5 2.5 C8.8 4.4 15.2 8.8 18.0 12.3 C15.0 12.6 13.1 13.0 11.7 13.4 L14.8 19.8 L12.3 21.0 L9.2 14.3 C7.2 15.4 6.2 16.8 5.4 18.2 L4.8 15.0 L3.9 17.6 C3.4 12.5 3.3 7.2 3.5 2.5 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.55" stroke-linejoin="round"/><path d="M5.2 5.4 Q8.0 9.0 9.6 11.8" fill="none" stroke="{ac}" stroke-width="1.1" stroke-linecap="round"/><circle cx="10.4" cy="12.2" r="1.15" fill="{a2}"/>"#
                ),
            )
        }
        PointerStyle::Eclipse => {
            let base = "M3.5 2.5 L18.2 12.0 L12.2 12.8 L15.4 19.8 L12.7 21.0 L9.4 14.0 L5.0 17.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="round"/><path d="M7.6 8.2 A2.7 2.7 0 1 1 6.2 12.4 A2.2 2.2 0 1 0 7.6 8.2 Z" fill="{ac}"/>"#
                ),
            )
        }
        PointerStyle::Aurora => {
            let base = "M3.5 2.5 C8.0 4.8 14.5 9.0 18.0 12.3 C14.5 12.8 12.4 13.0 11.4 13.3 L14.6 19.8 L12.0 21.0 L8.8 14.2 L4.8 18.0 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<defs><linearGradient id="aurPtr" x1="2" y1="2" x2="18" y2="20" gradientUnits="userSpaceOnUse"><stop offset="0%" stop-color="{st}"/><stop offset="100%" stop-color="{ac}"/></linearGradient></defs><path d="{base}" fill="{fl}" stroke="url(#aurPtr)" stroke-width="1.65" stroke-linejoin="round"/><path d="M4.8 4.4 L15.0 11.8 L10.2 12.3 Z" fill="{f2}"/><path d="M5.2 5.4 Q8.5 8.8 10.4 11.6" fill="none" stroke="{a2}" stroke-width="1.05" stroke-linecap="round"/>"#
                ),
            )
        }
        PointerStyle::Velvet => {
            let base = "M3.5 2.5 C8.5 5.0 14.6 9.4 17.6 12.2 C15.2 13.0 13.0 13.1 11.8 13.3 L14.6 19.6 C14.0 20.6 12.6 21.0 11.8 20.4 L8.8 14.1 C7.1 15.2 5.5 16.9 4.5 18.0 C3.6 13.5 3.4 7.8 3.5 2.5 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.65" stroke-linejoin="round"/><circle cx="9.2" cy="11.2" r="1.4" fill="{a2}"/><path d="M5.4 5.2 Q8.2 7.6 10.6 9.6" fill="none" stroke="{ac}" stroke-width="1.0" stroke-linecap="round" opacity="0.85"/>"#
                ),
            )
        }
        PointerStyle::Frost => {
            let base = "M3.5 2.5 L18.0 12.1 L12.0 12.8 L15.1 19.8 L12.5 20.9 L9.3 14.0 L5.0 17.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.55" stroke-linejoin="round"/><path d="M4.2 3.8 L16.2 11.6 L10.5 12.3 Z" fill="{a2}"/><path d="M4.6 4.4 L10.2 12.0 L5.6 16.0 Z" fill="{f2}"/><path d="M4.5 4.2 L9.8 12.2" stroke="{ac}" stroke-width="1.0"/>"#
                ),
            )
        }
        PointerStyle::Compass => {
            let base = "M3.5 2.5 L18.2 12.1 L12.0 12.8 L15.1 19.8 L12.4 20.9 L9.2 14.0 L5.0 17.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.55" stroke-linejoin="round"/><path d="M7.8 9.2 L9.6 11.0 L7.8 12.8 L6.0 11.0 Z" fill="{ac}"/>"#
                ),
            )
        }
        PointerStyle::Macos => {
            let base = "M3.5 2.5 L17.6 12.6 L11.6 13.0 L14.7 19.8 L12.2 21.0 L9.1 14.1 L4.7 17.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.8" stroke-linejoin="round"/><path d="M5.1 5.0 L13.8 11.4" stroke="{ac}" stroke-width="0.9" opacity="0.55" stroke-linecap="round"/>"#
                ),
            )
        }
        PointerStyle::Faceted => {
            let base = "M3.5 2.5 L18.0 12.2 L12.0 12.9 L15.0 19.8 L12.5 20.9 L9.4 14.1 L5.0 17.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.55" stroke-linejoin="round"/><path d="M4.3 3.7 L16.2 11.8 L10.2 12.6 Z" fill="{f2}"/><path d="M4.4 3.8 L9.8 12.5" stroke="{ac}" stroke-width="0.95" opacity="0.75"/>"#
                ),
            )
        }
        PointerStyle::AeroCockpit => {
            // Orbital Delta-Wing Avionics Pointer: swept delta fuselage + twin stabilizer notches + cyan reticle pip
            let base = "M3.5 2.5 L19.0 10.6 L14.8 12.2 L16.4 14.0 L12.2 13.6 L14.8 19.8 L12.4 20.8 L9.4 14.4 L5.2 17.6 L4.6 13.4 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.45" stroke-linejoin="miter"/><path d="M4.8 3.9 L16.6 10.4 L11.4 12.4 L6.0 15.2 Z" fill="{f2}"/><path d="M5.2 4.4 L11.4 12.4 M7.8 9.2 L13.2 10.6" stroke="{ac}" stroke-width="1.15" stroke-linecap="square"/><circle cx="5.2" cy="4.4" r="1.0" fill="{a2}"/>"#
                ),
            )
        }
        PointerStyle::ObsidianPillars => {
            // Brutalist Volcanic Basalt Chisel: monolithic stepped stone wedge + glowing amber magma cleft
            let base = "M3.5 2.5 L17.6 11.8 L17.6 13.4 L12.0 13.4 L14.6 20.2 L11.6 21.0 L8.8 14.2 L4.4 18.0 L3.5 16.4 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="miter"/><path d="M4.6 4.0 L16.4 12.0 L11.0 12.6 L4.6 15.6 Z" fill="{f2}"/><path d="M4.4 3.6 L8.6 9.8 L7.4 11.4 L11.8 19.8" fill="none" stroke="{ac}" stroke-width="1.3" stroke-linejoin="miter"/><path d="M5.4 5.2 L8.2 9.4" stroke="{a2}" stroke-width="0.9"/>"#
                ),
            )
        }
        PointerStyle::KyotoMirror => {
            // Urushi Calligraphy Brush Nib: graceful S-curve lacquer silhouette + water ripple halo + vermilion dot
            let base = "M3.5 2.5 C9.2 4.6 15.6 9.0 18.0 12.6 C15.2 13.4 12.8 13.2 11.6 13.6 L14.2 19.8 C13.2 20.8 11.8 20.9 11.2 19.8 L8.6 14.2 C6.4 15.6 5.0 17.2 4.0 18.6 C3.2 13.4 3.0 7.8 3.5 2.5 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="round"/><path d="M4.8 4.4 C9.2 6.0 13.8 9.2 15.8 11.8 C12.4 12.4 9.2 12.6 5.8 15.2 Z" fill="{f2}"/><circle cx="9.2" cy="10.8" r="2.6" fill="none" stroke="{a2}" stroke-width="0.95" opacity="0.85"/><circle cx="9.2" cy="10.8" r="1.25" fill="{ac}"/>"#
                ),
            )
        }
        PointerStyle::SolarisFrame => {
            // Eclipse Corona Astrolabe Needle: razor-slender pointer framing a glowing solar eclipse ring
            let base = "M3.5 2.5 L18.2 11.8 L12.2 12.8 L15.2 19.8 L12.8 21.0 L9.6 14.0 L5.0 17.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.45" stroke-linejoin="round"/><path d="M4.6 3.8 L15.8 11.2 L10.6 12.0 Z" fill="{f2}"/><circle cx="9.2" cy="10.2" r="2.6" fill="{fl}" stroke="{st}" stroke-width="1.25"/><path d="M7.6 8.2 A2.6 2.6 0 0 1 11.4 11.4" fill="none" stroke="{a2}" stroke-width="1.15" stroke-linecap="round"/><path d="M10.4 13.6 L13.8 19.6" stroke="{ac}" stroke-width="1.1" stroke-linecap="round"/>"#
                ),
            )
        }
        PointerStyle::NeonGridline => {
            // Laser-Etched Isometric CAD Vector Pointer: sharp polygonal outline + inner hollow laser frame + cyan axis cross
            let base = "M3.5 2.5 L18.6 11.6 L12.8 12.6 L16.0 19.8 L13.4 21.0 L10.0 13.8 L5.4 17.8 Z";
            (
                format!(r#"<path d="{base}" fill="{sh_c}"/>"#),
                format!(
                    r#"<path d="{base}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="miter"/><path d="M5.6 5.0 L14.8 10.8 L10.4 11.6 L6.6 14.8 Z" fill="{f2}" stroke="{ac}" stroke-width="1.05" stroke-linejoin="miter"/><path d="M1.2 2.5 H2.6 M3.5 0.4 V1.8 M11.4 14.4 L14.4 20.0" stroke="{a2}" stroke-width="1.1" stroke-linecap="square"/>"#
                ),
            )
        }
    };

    if mirror_x {
        (
            format!(r#"<g transform="translate(24,0) scale(-1,1)">{sh}</g>"#),
            format!(r#"<g transform="translate(24,0) scale(-1,1)">{fg}</g>"#),
        )
    } else {
        (sh, fg)
    }
}

/// Build clean 24x24 SVG markup for any cursor role and optional animation frame (`0..8`).
pub fn build_shape_svg(spec: &CursorSpec, shape: &str, frame: usize) -> String {
    let fl = spec.fill;
    let f2 = spec.fill2;
    let st = spec.stroke;
    let ac = spec.accent;
    let sh_c = spec.shadow_tint;
    let join = if spec.angular { "miter" } else { "round" };

    let drop = |sh: &str, fg: &str| {
        wrap_svg(&format!(
            r#"<g transform="translate(0.75,0.95)" opacity="0.40">{sh}</g>
{fg}"#
        ))
    };

    match shape {
        "left_ptr" => {
            let (sh, fg) = pointer_geometry(spec, false);
            drop(&sh, &fg)
        }
        "right_ptr" => {
            let (sh, fg) = pointer_geometry(spec, true);
            drop(&sh, &fg)
        }
        "hand2" => {
            let p = if spec.angular {
                "M8.2 2.4 H10.8 V9.2 H13.4 V8.4 H15.8 V9.4 H18.2 V10.8 H19.8 V16.4 L17.6 20.8 H8.4 L4.6 15.2 L5.9 13.0 L8.2 14.4 Z"
            } else {
                "M8.2 3.2 A1.3 1.3 0 0 1 10.8 3.2 V9.2 H12.4 A1.2 1.2 0 0 1 14.8 9.2 V10.0 H16.0 A1.1 1.1 0 0 1 18.2 10.0 V11.2 H19.2 A1.1 1.1 0 0 1 20.3 12.3 V16.4 C20.3 18.9 18.3 21.0 15.8 21.0 H9.6 C8.1 21.0 6.8 20.1 6.0 18.8 L4.2 15.6 A1.3 1.3 0 0 1 6.2 13.8 L8.2 15.2 Z"
            };
            let fg = format!(
                r#"<path d="{p}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="{join}"/><path d="M12.2 12.2 V17.4 M14.8 12.8 V17.4 M17.2 13.4 V17.4" stroke="{ac}" stroke-width="1.15" stroke-linecap="round"/>"#
            );
            drop(&format!(r#"<path d="{p}" fill="{sh_c}"/>"#), &fg)
        }
        "hand1" => {
            let p = "M6.5 9.0 A1.2 1.2 0 0 1 8.8 9.0 V5.8 A1.2 1.2 0 0 1 11.2 5.8 V4.6 A1.2 1.2 0 0 1 13.6 4.6 V6.0 A1.2 1.2 0 0 1 16.0 6.0 V8.2 A1.1 1.1 0 0 1 18.2 8.2 V14.8 C18.2 18.6 15.6 21.0 11.8 21.0 C8.4 21.0 6.2 18.6 5.2 15.4 L3.8 12.4 A1.2 1.2 0 0 1 5.9 11.2 L6.5 12.2 Z";
            let fg = format!(
                r#"<path d="{p}" fill="{fl}" stroke="{st}" stroke-width="1.45" stroke-linejoin="{join}"/><circle cx="11.8" cy="14.2" r="1.4" fill="{ac}"/>"#
            );
            drop(&format!(r#"<path d="{p}" fill="{sh_c}"/>"#), &fg)
        }
        "grabbing" => {
            let p = "M5.5 10.6 C5.5 8.8 7.6 8.2 8.4 9.6 V8.6 C8.4 7.2 10.8 7.2 10.8 8.6 V8.2 C10.8 6.8 13.4 6.8 13.4 8.2 V8.8 C13.4 7.6 16.0 7.6 16.0 9.0 V9.6 C16.0 8.5 18.4 8.8 18.4 10.6 V15.4 C18.4 18.6 15.8 20.8 12.0 20.8 C8.4 20.8 5.5 18.4 5.5 15.0 Z";
            let fg = format!(
                r#"<path d="{p}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="{join}"/><path d="M9.0 13.5 H15.0" stroke="{ac}" stroke-width="1.4" stroke-linecap="round"/>"#
            );
            drop(&format!(r#"<path d="{p}" fill="{sh_c}"/>"#), &fg)
        }
        "xterm" | "vertical-text" => {
            let beam = "M7.5 3.5 H16.5 M7.5 20.5 H16.5 M12.0 3.5 V20.5 M10.0 12.0 H14.0";
            let (halo, core) = match spec.key {
                "swiss" => ("#ffffff", "#0a0a0c"),
                "frost" => ("#0c233a", "#e8f6ff"),
                _ if st == "#0a0a0c" || st == "#0c233a" => (st, fl),
                _ => (fl, st),
            };
            let inner = format!(
                r#"<path d="{beam}" fill="none" stroke="{halo}" stroke-width="3.2" stroke-linecap="square" stroke-linejoin="miter"/><path d="{beam}" fill="none" stroke="{core}" stroke-width="1.45" stroke-linecap="square"/><circle cx="12.0" cy="12.0" r="1.25" fill="{ac}"/>"#
            );
            if shape == "vertical-text" {
                wrap_svg(&format!(r#"<g transform="rotate(90 12 12)">{inner}</g>"#))
            } else {
                wrap_svg(&inner)
            }
        }
        "crosshair" => wrap_svg(&format!(
            r#"<circle cx="12" cy="12" r="5.6" fill="none" stroke="{fl}" stroke-width="3.0"/><circle cx="12" cy="12" r="5.6" fill="none" stroke="{st}" stroke-width="1.35"/><path d="M12 2.2 V8.4 M12 15.6 V21.8 M2.2 12 H8.4 M15.6 12 H21.8" stroke="{fl}" stroke-width="3.2" stroke-linecap="square"/><path d="M12 2.2 V8.4 M12 15.6 V21.8 M2.2 12 H8.4 M15.6 12 H21.8" stroke="{st}" stroke-width="1.45" stroke-linecap="square"/><circle cx="12" cy="12" r="1.3" fill="{ac}"/>"#
        )),
        "plus" => wrap_svg(&format!(
            r#"<path d="M12 3.5 V20.5 M3.5 12 H20.5" stroke="{fl}" stroke-width="3.8" stroke-linecap="square"/><path d="M12 3.5 V20.5 M3.5 12 H20.5" stroke="{st}" stroke-width="1.7" stroke-linecap="square"/><rect x="10.8" y="10.8" width="2.4" height="2.4" fill="{ac}"/>"#
        )),
        "move" => {
            let p = "M12 2.0 L15.6 5.8 H13.5 V10.5 H18.2 V8.4 L22.0 12.0 L18.2 15.6 V13.5 H13.5 V18.2 H15.6 L12.0 22.0 L8.4 18.2 H10.5 V13.5 H5.8 V15.6 L2.0 12.0 L5.8 8.4 V10.5 H10.5 V5.8 H8.4 Z";
            let fg = format!(
                r#"<path d="{p}" fill="{fl}" stroke="{st}" stroke-width="1.2" stroke-linejoin="{join}"/><circle cx="12" cy="12" r="1.4" fill="{ac}"/>"#
            );
            drop(&format!(r#"<path d="{p}" fill="{sh_c}"/>"#), &fg)
        }
        "sb_h_double_arrow" | "sb_v_double_arrow" | "bd_double_arrow" | "fd_double_arrow" => {
            let p = "M2.0 12.0 L6.8 7.8 V10.5 H17.2 V7.8 L22.0 12.0 L17.2 16.2 V13.5 H6.8 V16.2 Z";
            let ang = match shape {
                "sb_v_double_arrow" => 90,
                "bd_double_arrow" => 45,
                "fd_double_arrow" => -45,
                _ => 0,
            };
            let sh = format!(r#"<g transform="rotate({ang} 12 12)"><path d="{p}" fill="{sh_c}"/></g>"#);
            let fg = format!(
                r#"<g transform="rotate({ang} 12 12)"><path d="{p}" fill="{fl}" stroke="{st}" stroke-width="1.4" stroke-linejoin="{join}"/><circle cx="12" cy="12" r="1.3" fill="{ac}"/></g>"#
            );
            drop(&sh, &fg)
        }
        "crossed_circle" => {
            let danger = spec.danger;
            let fg = format!(
                r#"<circle cx="12" cy="12" r="8.2" fill="{fl}" stroke="{danger}" stroke-width="1.9"/><path d="M6.4 6.4 L17.6 17.6" stroke="{danger}" stroke-width="2.1" stroke-linecap="round"/><circle cx="12" cy="12" r="8.2" fill="none" stroke="{st}" stroke-width="0.65" opacity="0.5"/>"#
            );
            drop(&format!(r#"<circle cx="12" cy="12" r="8.6" fill="{sh_c}"/>"#), &fg)
        }
        "wait" => {
            let rot = (frame % 8) * 45;
            let fg = format!(
                r#"<circle cx="12" cy="12" r="8.4" fill="{fl}" stroke="{f2}" stroke-width="2.4"/><g transform="rotate({rot} 12 12)"><path d="M12 3.6 A8.4 8.4 0 0 1 20.4 12" fill="none" stroke="{st}" stroke-width="2.2" stroke-linecap="round"/><path d="M12 20.4 A8.4 8.4 0 0 1 3.6 12" fill="none" stroke="{ac}" stroke-width="2.2" stroke-linecap="round"/></g><circle cx="12" cy="12" r="2.2" fill="{ac}"/>"#
            );
            drop(&format!(r#"<circle cx="12" cy="12" r="9.2" fill="{sh_c}"/>"#), &fg)
        }
        "left_ptr_watch" => {
            let rot = (frame % 8) * 45;
            let (sh_p, fg_p) = pointer_geometry(spec, false);
            let sh = format!(
                r#"<g transform="scale(0.84)">{sh_p}</g><circle cx="16.8" cy="16.8" r="5.2" fill="{sh_c}"/>"#
            );
            let fg = format!(
                r#"<g transform="scale(0.84)">{fg_p}</g><circle cx="16.8" cy="16.8" r="5.0" fill="{fl}" stroke="{f2}" stroke-width="1.3"/><g transform="rotate({rot} 16.8 16.8)"><path d="M16.8 12.6 A4.2 4.2 0 0 1 21.0 16.8" fill="none" stroke="{st}" stroke-width="1.8" stroke-linecap="round"/><path d="M16.8 21.0 A4.2 4.2 0 0 1 12.6 16.8" fill="none" stroke="{ac}" stroke-width="1.8" stroke-linecap="round"/></g>"#
            );
            drop(&sh, &fg)
        }
        "pencil" => {
            let p = "M4.0 20.0 L5.4 14.4 L16.2 3.6 L20.4 7.8 L9.6 18.6 Z";
            let fg = format!(
                r#"<path d="{p}" fill="{fl}" stroke="{st}" stroke-width="1.5" stroke-linejoin="{join}"/><path d="M14.2 5.6 L18.4 9.8" stroke="{ac}" stroke-width="1.4"/><circle cx="4.6" cy="19.4" r="1.1" fill="{ac}"/>"#
            );
            drop(&format!(r#"<path d="{p}" fill="{sh_c}"/>"#), &fg)
        }
        "zoom-in" | "zoom-out" => {
            let sym = if shape == "zoom-in" {
                r#"<path d="M10.5 7.5 V13.5 M7.5 10.5 H13.5"/>"#
            } else {
                r#"<path d="M7.5 10.5 H13.5"/>"#
            };
            let fg = format!(
                r#"<path d="M15.0 15.0 L20.8 20.8" stroke="{st}" stroke-width="2.6" stroke-linecap="round"/><circle cx="10.5" cy="10.5" r="6.4" fill="{fl}" stroke="{st}" stroke-width="1.6"/><g stroke="{ac}" stroke-width="1.8" stroke-linecap="round">{sym}</g>"#
            );
            drop(&format!(r#"<circle cx="10.5" cy="10.5" r="7.0" fill="{sh_c}"/>"#), &fg)
        }
        _ => {
            // Badged pointer variants: question_arrow, copy, link, dnd-ask
            let (sh_p, fg_p) = pointer_geometry(spec, false);
            let rx = if spec.angular { "1.2" } else { "4.8" };
            let glyph = match shape {
                "question_arrow" => format!(
                    r#"<path d="M15.3 15.4 A1.8 1.8 0 0 1 18.6 16.3 C18.6 17.5 17.0 17.6 17.0 18.7" fill="none" stroke="{ac}" stroke-width="1.5" stroke-linecap="round"/><circle cx="17.0" cy="20.4" r="0.9" fill="{ac}"/>"#
                ),
                "copy" => format!(
                    r#"<path d="M17.0 14.4 V20.0 M14.2 17.2 H19.8" stroke="{ac}" stroke-width="1.8" stroke-linecap="round"/>"#
                ),
                "link" => format!(
                    r#"<path d="M14.4 19.6 L19.6 14.4 M15.6 14.4 H19.6 V18.4" fill="none" stroke="{ac}" stroke-width="1.65" stroke-linecap="round" stroke-linejoin="round"/>"#
                ),
                _ => format!(
                    r#"<path d="M14.4 15.2 H19.6 M14.4 17.4 H19.6 M14.4 19.6 H18.2" stroke="{ac}" stroke-width="1.4" stroke-linecap="round"/>"#
                ),
            };
            let sh = format!(
                r#"<g transform="scale(0.84)">{sh_p}</g><rect x="11.8" y="12.2" width="10.4" height="10.0" rx="2" fill="{sh_c}"/>"#
            );
            let fg = format!(
                r#"<g transform="scale(0.84)">{fg_p}</g><rect x="11.8" y="12.2" width="10.4" height="10.0" rx="{rx}" fill="{fl}" stroke="{st}" stroke-width="1.35"/>{glyph}"#
            );
            drop(&sh, &fg)
        }
    }
}
