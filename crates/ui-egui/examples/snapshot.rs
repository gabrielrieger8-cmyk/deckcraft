//! Renders the whole DeckCraft window offscreen (wgpu, no window) to a PNG.
//!
//! ```sh
//! cargo run -p deckcraft-ui-egui --example snapshot -- [--sample] [--size 1440x900] [--scale 2]
//!   [--tab Insert] [--dark] [--mac] [--mac-icons] [--glass 90] [--cmd 'id={json}']... [--dialog id]
//!   [--hover x,y] [--click x,y] [--right-click x,y]... out.png
//! ```
//!
//! `--mac` turns the macOS style interface on, and `--mac-icons` its outline icons with it. `--glass N` makes the title area translucent at
//! N percent over a loud backdrop, which stands in for the desktop behind a real window.
//! Pointer steps run in order, in points.

use deckcraft_engine::Session;
use deckcraft_ui_egui::{Services, SlideApp};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut sample = false;
    let mut size = (1440.0f32, 900.0f32);
    let mut scale = 2.0f32;
    let mut cmds: Vec<String> = vec![];
    let mut tab = None;
    let mut dark = false;
    let mut mac = false;
    let mut mac_icons = false;
    let mut glass: Option<u8> = None;
    let mut dialog: Option<String> = None;
    let mut pointer: Vec<(String, f32, f32)> = vec![];
    let mut out = "snapshot.png".to_string();
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--sample" => sample = true,
            "--dark" => dark = true,
            "--mac" => mac = true,
            "--mac-icons" => mac_icons = true,
            "--size" => {
                i += 1;
                if let Some((w, h)) = args.get(i).and_then(|s| s.split_once('x')) {
                    size = (w.parse().unwrap_or(1440.0), h.parse().unwrap_or(900.0));
                }
            }
            "--scale" => {
                i += 1;
                scale = args.get(i).and_then(|s| s.parse().ok()).unwrap_or(2.0);
            }
            "--glass" => {
                i += 1;
                glass = args.get(i).and_then(|s| s.parse().ok());
            }
            "--tab" => {
                i += 1;
                tab = args.get(i).cloned();
            }
            "--cmd" => {
                i += 1;
                cmds.extend(args.get(i).cloned());
            }
            "--dialog" => {
                i += 1;
                dialog = args.get(i).cloned();
            }
            "--click" | "--right-click" | "--hover" => {
                let kind = args[i].clone();
                i += 1;
                if let Some((x, y)) = args.get(i).and_then(|a| a.split_once(',')) {
                    pointer.push((kind, x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0)));
                }
            }
            other => out = other.to_string(),
        }
        i += 1;
    }
    let mut app = SlideApp::new(Session::with_new(), Services::default());
    if sample {
        app.session = Session::new();
        deckcraft_engine::sample::open_sample(&mut app.session)?;
    }
    app.ui.brightness = if dark { deckcraft_ui_egui::theme::Brightness::Dark } else { deckcraft_ui_egui::theme::Brightness::Light };
    app.ui.mac_style = mac;
    app.ui.mac_icons = mac_icons;
    if let Some(opacity) = glass {
        app.ui.glass_top = true;
        app.ui.glass_opacity = opacity;
        app.translucent_window = true;
    }
    if let Some(t) = tab {
        app.ui.tab = t;
    }
    for c in &cmds {
        let (id, p) = c.split_once('=').map(|(a, b)| (a.to_string(), serde_json::from_str(b).unwrap_or(json!({})))).unwrap_or((c.clone(), json!({})));
        if let Err(e) = app.run(&id, p) {
            eprintln!("{id}: {e}");
        }
    }
    if let Some(d) = &dialog {
        app.run("app.dialog", json!({"id": d}))?;
    }
    let backdrop = glass.is_some();
    let mut harness =
        egui_kittest::Harness::builder().with_size(egui::vec2(size.0, size.1)).with_pixels_per_point(scale).with_max_steps(12).wgpu().build_ui_state(
            move |ui, app: &mut SlideApp| {
                if backdrop {
                    // What a translucent window would have behind it: stripes no interface colour is.
                    let r = ui.max_rect();
                    let stripes = (r.width() / 40.0).ceil() as usize;
                    for n in 0..stripes {
                        let c = if n % 2 == 0 { egui::Color32::from_rgb(0xD0, 0x20, 0x20) } else { egui::Color32::from_rgb(0x20, 0x60, 0xD0) };
                        let x = r.left() + n as f32 * 40.0;
                        ui.painter().rect_filled(egui::Rect::from_min_max(egui::pos2(x, r.top()), egui::pos2(x + 40.0, r.bottom())), 0.0, c);
                    }
                }
                let ctx = ui.ctx().clone();
                app.logic(&ctx);
                app.ui(ui);
            },
            app,
        );
    harness.run_steps(10);
    for (kind, x, y) in &pointer {
        let at = egui::pos2(*x, *y);
        harness.input_mut().events.push(egui::Event::PointerMoved(at));
        harness.run_steps(2);
        let button = match kind.as_str() {
            "--click" => Some(egui::PointerButton::Primary),
            "--right-click" => Some(egui::PointerButton::Secondary),
            _ => None,
        };
        if let Some(button) = button {
            for pressed in [true, false] {
                harness.input_mut().events.push(egui::Event::PointerButton { pos: at, button, pressed, modifiers: egui::Modifiers::NONE });
                harness.run_steps(2);
            }
        }
        harness.run_steps(6);
    }
    let image = harness.render()?;
    if let Some(dir) = std::path::Path::new(&out).parent() {
        std::fs::create_dir_all(dir)?;
    }
    image.save(&out)?;
    eprintln!("wrote {out} ({}x{})", image.width(), image.height());
    Ok(())
}
