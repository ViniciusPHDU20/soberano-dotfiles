// Teste isolado de captura: escreve o preview da primeira janela em PPM.
#[path = "../src/capture.rs"]
mod capture;

fn main() {
    let mut capturer = capture::Capturer::new().expect("sem ext-image-copy-capture");
    for toplevel in capturer.toplevels() {
        println!("{} | {} | {}", toplevel.identifier, toplevel.app_id, toplevel.title);
    }
    let targets = capturer.toplevels();
    let Some(first) = targets.first() else {
        println!("nenhuma janela");
        return;
    };
    match capturer.capture(&first.identifier, 320, 180) {
        Some(preview) => {
            let mut ppm = format!("P6\n{} {}\n255\n", preview.width, preview.height).into_bytes();
            for pixel in preview.bytes.as_chunks::<4>().0 {
                ppm.extend_from_slice(&[pixel[2], pixel[1], pixel[0]]);
            }
            std::fs::write("/tmp/opencode/preview.ppm", ppm).unwrap();
            println!("ok: {}x{} -> /tmp/opencode/preview.ppm", preview.width, preview.height);
        }
        None => println!("captura falhou"),
    }
}
