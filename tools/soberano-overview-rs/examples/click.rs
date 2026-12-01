// Clique sintético via zwlr_virtual_pointer: útil para testar o overview.
// uso: click X Y [left|middle]
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::{wl_pointer, wl_registry};
use wayland_client::{Connection, Dispatch, QueueHandle};
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1;
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1;

#[derive(Default)]
struct State;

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

impl Dispatch<ZwlrVirtualPointerManagerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwlrVirtualPointerManagerV1,
        _: <ZwlrVirtualPointerManagerV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

impl Dispatch<ZwlrVirtualPointerV1, ()> for State {
    fn event(
        _: &mut Self,
        _: &ZwlrVirtualPointerV1,
        _: <ZwlrVirtualPointerV1 as wayland_client::Proxy>::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let drag = args.get(1).map(String::as_str) == Some("drag");
    let hover = args.get(1).map(String::as_str) == Some("move");
    let offset = if drag || hover { 1 } else { 0 };
    let x: u32 = args.get(1 + offset).and_then(|v| v.parse().ok()).unwrap_or(960);
    let y: u32 = args.get(2 + offset).and_then(|v| v.parse().ok()).unwrap_or(540);
    let button = match args.get(3 + offset).map(String::as_str) {
        Some("middle") => 0x112,
        _ => 0x110,
    };

    let connection = Connection::connect_to_env().expect("wayland");
    let (globals, mut queue) = registry_queue_init::<State>(&connection).expect("registry");
    let qh = queue.handle();
    let mut state = State;
    queue.roundtrip(&mut state).unwrap();

    let manager: ZwlrVirtualPointerManagerV1 = globals.bind(&qh, 2..=2, ()).expect("virtual pointer");
    let pointer = manager.create_virtual_pointer(None, &qh, ());
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u32;

    pointer.motion_absolute(now, x, y, 1920, 1080);
    pointer.frame();
    queue.roundtrip(&mut state).unwrap();
    std::thread::sleep(Duration::from_millis(80));

    if hover {
        return;
    }

    pointer.button(now + 80, button, wl_pointer::ButtonState::Pressed);
    pointer.frame();
    queue.roundtrip(&mut state).unwrap();
    std::thread::sleep(Duration::from_millis(60));

    let mut stamp = now + 160;
    if drag {
        let target_x: u32 = args.get(3 + offset).and_then(|v| v.parse().ok()).unwrap_or(x + 400);
        let target_y: u32 = args.get(4 + offset).and_then(|v| v.parse().ok()).unwrap_or(y);
        let steps = 12;
        for step in 1..=steps {
            let nx = x as i32 + (target_x as i32 - x as i32) * step / steps;
            let ny = y as i32 + (target_y as i32 - y as i32) * step / steps;
            pointer.motion_absolute(stamp, nx as u32, ny as u32, 1920, 1080);
            pointer.frame();
            queue.roundtrip(&mut state).unwrap();
            stamp += 25;
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    pointer.button(stamp + 20, button, wl_pointer::ButtonState::Released);
    pointer.frame();
    queue.roundtrip(&mut state).unwrap();
    std::thread::sleep(Duration::from_millis(80));
}
