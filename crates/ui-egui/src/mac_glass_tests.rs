//! The macOS style interface, the translucent title area and the mouse wheel preferences: view
//! preferences, each off (or at its plain value) by default.
//!
//! The macOS style draws a round close button at the right of the title bar, rounds menus and
//! highlights their rows in the system blue and lowers dialog title bars; with its icons
//! preference it also draws the icons as one-colour outlines. The translucent title area paints the title bar and the ribbon's strip with
//! a tint the desktop behind the window shows through, in a window the host created with a
//! transparent surface.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use egui::{Color32, Event, Modifiers, PointerButton, Shape, vec2};
use egui_kittest::kittest::Queryable;

use super::*;
use crate::icons::{self, Icon};
use crate::theme::Tokens;

type Harness = egui_kittest::Harness<'static, SlideApp>;

const CLOSE_RED: Color32 = Color32::from_rgb(0xFF, 0x5F, 0x57);
const SIZE: egui::Vec2 = vec2(1400.0, 800.0);

fn harness(setup: impl FnOnce(&mut SlideApp)) -> Harness {
    let mut app = SlideApp::new(Session::with_new(), Services::default());
    setup(&mut app);
    let mut h = egui_kittest::Harness::builder().with_size(SIZE).build_ui_state(
        |ui, app: &mut SlideApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    );
    h.run_steps(4);
    h
}

fn each(shape: &Shape, f: &mut dyn FnMut(&Shape)) {
    match shape {
        Shape::Vec(v) => v.iter().for_each(|s| each(s, f)),
        other => f(other),
    }
}

fn shapes(h: &Harness, mut f: impl FnMut(&Shape)) {
    for clipped in &h.output().shapes {
        each(&clipped.shape, &mut f);
    }
}

/// The centres of the circles filled with `fill`.
fn circles(h: &Harness, fill: Color32) -> Vec<egui::Pos2> {
    let mut out = Vec::new();
    shapes(h, |s| {
        if let Shape::Circle(c) = s
            && c.fill == fill
        {
            out.push(c.center);
        }
    });
    out
}

/// The fills of the wide rectangles (panel backgrounds) that start above `y`.
fn panel_fills(h: &Harness, y: f32) -> Vec<Color32> {
    let mut out = Vec::new();
    shapes(h, |s| {
        if let Shape::Rect(r) = s
            && r.rect.width() > SIZE.x - 100.0
            && r.rect.top() < y
            && r.fill != Color32::TRANSPARENT
        {
            out.push(r.fill);
        }
    });
    out
}

fn click(h: &mut Harness, at: egui::Pos2) {
    h.input_mut().events.push(Event::PointerMoved(at));
    h.run_steps(2);
    for pressed in [true, false] {
        h.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        h.run_steps(2);
    }
}

// ---------------------------------------------------------------------------------------------
// The macOS style interface
// ---------------------------------------------------------------------------------------------

#[test]
fn the_mac_style_is_off_by_default_and_saved_with_the_preferences() {
    assert!(!UiState::default().mac_style);
    let h = harness(|_| {});
    assert!(!theme::mac_style(&h.ctx));
    assert!(!Tokens::get(&h.ctx).mac);
    assert!(circles(&h, CLOSE_RED).is_empty(), "no close button is drawn");
    let saved = serde_json::to_value(UiState { mac_style: true, ..Default::default() }).unwrap();
    assert_eq!(saved["macStyle"], json!(true));
    assert!(serde_json::from_value::<UiState>(saved).unwrap().mac_style);
    assert!(!serde_json::from_value::<UiState>(json!({})).unwrap().mac_style);
}

#[test]
fn turned_on_it_draws_the_close_button_and_installs_the_rounder_visuals() {
    let mut h = harness(|_| {});
    let radius_before = h.ctx.global_style().visuals.menu_corner_radius;
    assert_eq!(h.state_mut().run("view.macStyle", json!({"on": true})), Ok(json!({"on": true})));
    h.run_steps(4);
    assert!(Tokens::get(&h.ctx).mac);
    // The one window button, at the right end of the title bar.
    let lights = circles(&h, CLOSE_RED);
    assert_eq!(lights.len(), 1, "{lights:?}");
    assert!(lights[0].x > SIZE.x - 40.0 && lights[0].y < ribbon::TITLE_H, "{lights:?}");
    assert!(h.ctx.global_style().visuals.menu_corner_radius.nw > radius_before.nw, "menus are rounder");
    // And back.
    assert_eq!(h.state_mut().run("view.macStyle", json!({})), Ok(json!({"on": false})));
    h.run_steps(4);
    assert!(circles(&h, CLOSE_RED).is_empty());
    assert_eq!(h.ctx.global_style().visuals.menu_corner_radius, radius_before);
}

#[test]
fn the_close_button_asks_the_window_to_close() {
    let mut h = harness(|app| app.ui.mac_style = true);
    let at = circles(&h, CLOSE_RED)[0];
    let closes =
        |h: &Harness| h.output().viewport_output.values().flat_map(|v| &v.commands).filter(|c| matches!(c, egui::ViewportCommand::Close)).count();
    assert_eq!(closes(&h), 0);
    h.input_mut().events.push(Event::PointerMoved(at));
    h.run_steps(2);
    h.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    h.run_steps(1);
    h.input_mut().events.push(Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    h.step();
    assert_eq!(closes(&h), 1, "one click, one close request");
}

/// The stroke and fill colours `icon` is drawn with at 24 points, with the macOS style interface
/// `mac` and its icons preference `mac_icons`.
fn icon_colours(icon: Icon, mac: bool, mac_icons: bool) -> Vec<Color32> {
    let ink = Color32::from_rgb(0x24, 0x24, 0x24);
    let mut h = egui_kittest::Harness::builder().with_size(vec2(60.0, 60.0)).build_ui(move |ui| {
        theme::set_mac_style(ui.ctx(), mac);
        theme::set_mac_icons(ui.ctx(), mac_icons);
        icons::paint(ui.painter(), egui::Rect::from_min_size(egui::pos2(10.0, 10.0), vec2(24.0, 24.0)), icon, ink, false);
    });
    h.run();
    let mut out = Vec::new();
    // Only what is drawn in the icon's own box: the rest is the harness's background.
    let cell = egui::Rect::from_min_size(egui::pos2(8.0, 8.0), vec2(28.0, 28.0));
    for clipped in &h.output().shapes {
        each(&clipped.shape, &mut |s| {
            if !cell.contains_rect(s.visual_bounding_rect()) {
                return;
            }
            match s {
                Shape::Path(p) => {
                    if let egui::epaint::ColorMode::Solid(c) = p.stroke.color {
                        out.push(c);
                    }
                    out.push(p.fill);
                }
                Shape::Circle(c) => out.extend([c.fill, c.stroke.color]),
                // (An empty one is the harness's own frame.)
                Shape::Rect(r) if r.rect.is_positive() => out.extend([r.fill, r.stroke.color]),
                Shape::Mesh(m) => out.extend(m.vertices.iter().map(|v| v.color)),
                Shape::LineSegment { stroke, .. } => out.push(stroke.color),
                _ => {}
            }
        });
    }
    out.retain(|c| *c != Color32::TRANSPARENT && c.a() == 255);
    out
}

#[test]
fn icons_are_outlines_in_one_colour() {
    let ink = Color32::from_rgb(0x24, 0x24, 0x24);
    for icon in [Icon::Paste, Icon::NewSlide, Icon::Shapes, Icon::Chart, Icon::BringToFront] {
        let own = icon_colours(icon, false, false);
        assert!(own.iter().any(|c| *c != ink), "{icon:?}: DeckCraft's own drawing has an accent colour");
        let mac = icon_colours(icon, true, true);
        assert!(!mac.is_empty() && mac.iter().all(|c| *c == ink), "{icon:?} with the macOS style icons: {mac:?}");
    }
}

#[test]
fn the_macos_style_keeps_the_original_icons_until_its_icons_are_asked_for() {
    // Off by default, saved with the preferences, and a command of its own.
    assert!(!UiState::default().mac_icons);
    let saved = serde_json::to_value(UiState { mac_icons: true, ..Default::default() }).unwrap();
    assert_eq!(saved["macIcons"], json!(true));
    assert!(serde_json::from_value::<UiState>(saved).unwrap().mac_icons);
    assert!(!serde_json::from_value::<UiState>(json!({"macStyle": true})).unwrap().mac_icons);
    // The style alone: every icon is DeckCraft's own drawing, in its own colours.
    for icon in [Icon::Paste, Icon::NewSlide, Icon::Shapes, Icon::Chart, Icon::BringToFront, Icon::Cut, Icon::Bold, Icon::Save] {
        let own = icon_colours(icon, false, false);
        assert_eq!(icon_colours(icon, true, false), own, "{icon:?} with the macOS style alone");
        // The icons preference without the style changes nothing either.
        assert_eq!(icon_colours(icon, false, true), own, "{icon:?} with the icons preference alone");
        assert_ne!(icon_colours(icon, true, true), own, "{icon:?} with both");
    }
    // In the app: the style is on and the rest of it shows, the icons are not asked for.
    let mut h = harness(|app| app.ui.mac_style = true);
    assert!(theme::mac_style(&h.ctx) && !theme::mac_icons(&h.ctx));
    let t = Tokens::get(&h.ctx);
    assert!(t.mac && !t.mac_icons);
    assert_eq!(circles(&h, CLOSE_RED).len(), 1, "the close button is still drawn");
    assert_eq!(h.state_mut().run("view.macIcons", json!({"on": true})), Ok(json!({"on": true})));
    h.run_steps(3);
    assert!(theme::mac_icons(&h.ctx) && Tokens::get(&h.ctx).mac_icons);
    // Without the style the icons are DeckCraft's own, whatever the preference says.
    assert_eq!(h.state_mut().run("view.macStyle", json!({"on": false})), Ok(json!({"on": false})));
    h.run_steps(3);
    assert!(h.state().ui.mac_icons && !theme::mac_icons(&h.ctx) && !Tokens::get(&h.ctx).mac_icons);
    assert_eq!(h.state_mut().run("view.macIcons", json!({})), Ok(json!({"on": false})));
}

#[test]
fn a_menu_row_under_the_pointer_is_highlighted_in_the_system_blue() {
    for mac in [false, true] {
        let mut h = egui_kittest::Harness::builder().with_size(vec2(400.0, 300.0)).build_ui(move |ui| {
            theme::install_fonts(ui.ctx());
            if theme::mac_style(ui.ctx()) != mac {
                theme::set_mac_style(ui.ctx(), mac);
                theme::apply(ui.ctx(), &Tokens::light());
            }
            let b = ui.button("Open the menu");
            crate::widgets::menu(&b).show(|ui| {
                let _ = crate::widgets::small_button(ui, Icon::Copy, "Copy", true, false);
                let _ = ui.button("Plain row");
            });
        });
        h.run_steps(3);
        h.get_by_label("Open the menu").click();
        h.run_steps(3);
        for label in ["Copy", "Plain row"] {
            let at = h.get_by_label(label).rect().center();
            h.input_mut().events.push(Event::PointerMoved(at));
            h.run_steps(3);
            let mut blue = 0;
            for clipped in &h.output().shapes {
                each(&clipped.shape, &mut |s| {
                    if let Shape::Rect(r) = s
                        && r.fill == theme::MAC_HIGHLIGHT
                    {
                        blue += 1;
                    }
                });
            }
            assert_eq!(blue > 0, mac, "{label} highlighted in blue with the macOS style {mac}");
        }
    }
}

/// The title's top, the question's top and the three answer buttons' left and right edges of the
/// "save the changes?" dialog.
fn close_dialog(mac: bool) -> (f32, f32, [egui::Rect; 3]) {
    let mut h = harness(|app| {
        app.ui.mac_style = mac;
        app.dialog = Some(dialogs::Dialog::new("close"));
    });
    h.run_steps(4);
    let question = h.get_by_label_contains("Do you want to save").rect();
    let title = h.get_by_label("DeckCraft").rect();
    let answers = ["Don't Save", "Cancel", "Save"].map(|l| h.get_by_label(l).rect());
    (title.top(), question.top(), answers)
}

#[test]
fn a_dialog_has_a_lower_title_bar_and_centred_answer_buttons() {
    let (title, question, plain) = close_dialog(false);
    let (mac_title, mac_question, mac) = close_dialog(true);
    assert!(mac_question - mac_title < question - title - 2.0, "the title bar is lower: {} against {}", mac_question - mac_title, question - title);
    // Plain: Don't Save at the left, Save at the far right. macOS style: the three side by side,
    // Save last, centred between where the other two layouts' ends are.
    assert!(plain[0].left() < plain[1].left() && plain[1].right() < plain[2].left());
    assert!(mac[0].right() < mac[1].left() && mac[1].right() < mac[2].left(), "{mac:?}");
    let gaps = (mac[1].left() - mac[0].right(), mac[2].left() - mac[1].right());
    assert!((gaps.0 - gaps.1).abs() < 0.5 && gaps.0 < 12.0, "side by side: {gaps:?}");
    let middle = (mac[0].left() + mac[2].right()) / 2.0;
    assert!((middle - SIZE.x / 2.0).abs() < 2.0, "centred in the dialog: {middle}");
}

#[test]
fn the_user_s_san_francisco_faces_lead_the_interface_families_only_when_they_are_installed() {
    let dir = std::env::temp_dir().join(format!("deckcraft-sf-fonts-{}", std::process::id()));
    let family = dir.join("apple-sf-pro");
    std::fs::create_dir_all(&family).unwrap();
    // A real font under the San Francisco file names (the test ships none of Apple's): the
    // interface's own regular face, taken from the definitions.
    let plain = theme::font_definitions(&[]);
    let face = plain.families[&egui::FontFamily::Proportional].first().and_then(|n| plain.font_data.get(n)).expect("an interface face");
    std::fs::write(family.join("SF-Pro-Text-Regular.otf"), face.bytes()).unwrap();
    std::fs::write(family.join("SF-Pro-Text-Semibold.otf"), b"not a font").unwrap();
    let dirs = [dir.clone(), dir.join("missing")];
    let found = theme::installed_in(&dirs, &["SF-Pro-Text-Semibold.otf", "SF-Pro-Text-Regular.otf", "SF-Pro.ttf"]);
    let names: Vec<_> = found.iter().map(|p| p.file_name().unwrap().to_string_lossy().into_owned()).collect();
    assert_eq!(names, ["SF-Pro-Text-Semibold.otf", "SF-Pro-Text-Regular.otf"], "in the order asked for, one folder down");
    let mut defs = theme::font_definitions(&[]);
    theme::lead_with_san_francisco(&mut defs, &dirs);
    assert_eq!(defs.families[&egui::FontFamily::Proportional][0], "san-francisco-regular");
    // The semibold file is not a font: the bold family keeps its own first face.
    let bold = egui::FontFamily::Name("bold".into());
    assert_eq!(defs.families[&bold][0], plain.families[&bold][0]);
    assert!(!defs.font_data.contains_key("san-francisco-bold"));
    // Nothing installed: nothing changes.
    let mut none = theme::font_definitions(&[]);
    theme::lead_with_san_francisco(&mut none, &[dir.join("missing")]);
    assert_eq!(none.families, plain.families);
    let _ = std::fs::remove_dir_all(&dir);
}

// ---------------------------------------------------------------------------------------------
// The translucent title area
// ---------------------------------------------------------------------------------------------

#[test]
fn the_translucent_title_area_is_off_by_default_and_saved_with_the_preferences() {
    assert!(!UiState::default().glass_top);
    let h = harness(|app| app.translucent_window = true);
    assert!(!theme::glass(&h.ctx));
    let t = Tokens::get(&h.ctx);
    assert_eq!(t.top_fill(), t.chrome, "the title area is opaque");
    let saved = serde_json::to_value(UiState { glass_top: true, ..Default::default() }).unwrap();
    assert_eq!(saved["glassTop"], json!(true));
    assert!(serde_json::from_value::<UiState>(saved).unwrap().glass_top);
    assert!(!serde_json::from_value::<UiState>(json!({})).unwrap().glass_top);
    // The tint: 90 % unless the file says otherwise, clamped, and never an error.
    let opacity = |v: Value| serde_json::from_value::<UiState>(json!({"glassOpacity": v})).unwrap().glass_opacity;
    assert_eq!(serde_json::from_value::<UiState>(json!({})).unwrap().glass_opacity, 90);
    assert_eq!((opacity(json!(75)), opacity(json!(300)), opacity(json!(0)), opacity(json!("thick"))), (75, 100, 40, 90));
}

#[test]
fn in_a_transparent_window_the_title_bar_and_the_ribbon_strip_are_translucent() {
    let h = harness(|app| {
        app.ui.glass_top = true;
        app.translucent_window = true;
    });
    let t = Tokens::get(&h.ctx);
    assert!(t.glass);
    let fill = t.top_fill();
    assert!(fill.a() > 200 && fill.a() < 255, "a hint of the desktop, not a view of it: alpha {}", fill.a());
    // The title bar and the ribbon panel are painted with it, and nothing else is.
    let top = panel_fills(&h, 60.0);
    assert_eq!(top.iter().filter(|c| **c == fill).count(), 2, "{top:?}");
    let mut translucent_below = 0;
    shapes(&h, |s| {
        if let Shape::Rect(r) = s
            && r.rect.width() > SIZE.x - 100.0
            && r.rect.top() > 200.0
            && r.fill == fill
        {
            translucent_below += 1;
        }
    });
    assert_eq!(translucent_below, 0, "the slide area and the status bar stay opaque");
    // Both themes keep their text readable over the tint on a mid-grey desktop.
    for t in [Tokens::light(), Tokens::dark()] {
        let t = Tokens { glass: true, ..t };
        let a = f32::from(t.top_fill().a()) / 255.0;
        let over = |c: u8| f32::from(c) * a + 128.0 * (1.0 - a);
        let lum = |c: Color32| 0.2126 * over(c.r()) + 0.7152 * over(c.g()) + 0.0722 * over(c.b());
        let text = 0.2126 * f32::from(t.text.r()) + 0.7152 * f32::from(t.text.g()) + 0.0722 * f32::from(t.text.b());
        assert!((lum(t.chrome) - text).abs() > 140.0, "text stays far from the tinted bar: {} against {text}", lum(t.chrome));
    }
}

#[test]
fn in_an_opaque_window_the_preference_changes_nothing() {
    let h = harness(|app| app.ui.glass_top = true);
    assert!(!theme::glass(&h.ctx));
    let t = Tokens::get(&h.ctx);
    assert_eq!(t.top_fill(), t.chrome);
    let fills = panel_fills(&h, 60.0);
    assert!(fills.len() >= 2 && fills.iter().all(|c| c.is_opaque()), "{fills:?}");
}

#[test]
fn the_command_toggles_the_translucent_title_area_and_sets_its_opacity() {
    let mut h = harness(|app| app.translucent_window = true);
    assert_eq!(h.state_mut().run("view.glassTop", json!({"on": true})), Ok(json!({"on": true, "opacity": 90, "active": true})));
    h.run_steps(3);
    assert_eq!(theme::glass_alpha(&h.ctx), Some(230));
    // The opacity alone changes the tint and leaves the switch on; it is clamped.
    assert_eq!(h.state_mut().run("view.glassTop", json!({"opacity": 70})), Ok(json!({"on": true, "opacity": 70, "active": true})));
    h.run_steps(3);
    assert_eq!(theme::glass_alpha(&h.ctx), Some(179));
    assert_eq!(h.state_mut().run("view.glassTop", json!({"opacity": 5})), Ok(json!({"on": true, "opacity": 40, "active": true})));
    assert!(h.state_mut().run("view.glassTop", json!({"opacity": "thick"})).is_err());
    assert_eq!(h.state_mut().run("view.glassTop", json!({})), Ok(json!({"on": false, "opacity": 40, "active": false})));
    h.run_steps(3);
    assert!(!theme::glass(&h.ctx));
}

// ---------------------------------------------------------------------------------------------
// The mouse wheel
// ---------------------------------------------------------------------------------------------

fn wheel(unit: egui::MouseWheelUnit, lines: f32) -> Event {
    let source = if unit == egui::MouseWheelUnit::Point { egui::MouseWheelSource::Trackpad } else { egui::MouseWheelSource::Wheel };
    Event::MouseWheel { unit, delta: vec2(0.0, lines), phase: egui::TouchPhase::Move, source, modifiers: Modifiers::NONE }
}

/// The points one wheel line scrolls after `events` reach the app at `time`.
fn line_speed(app: &mut SlideApp, ctx: &egui::Context, time: f64, events: Vec<Event>) -> f32 {
    let mut raw = egui::RawInput { time: Some(time), events, ..Default::default() };
    app.raw_input_hook(ctx, &mut raw);
    ctx.options(|o| o.input_options.line_scroll_speed)
}

#[test]
fn the_wheel_preferences_are_plain_by_default_clamped_and_saved() {
    let d = UiState::default();
    assert_eq!((d.wheel_speed, d.wheel_acceleration), (100, 1));
    let mut app = SlideApp::new(Session::with_new(), Services::default());
    assert_eq!(app.run("options.wheelSpeed", json!({"percent": 50})), Ok(json!({"percent": 50})));
    assert_eq!(app.run("options.wheelSpeed", json!({"percent": 9000})), Ok(json!({"percent": 400})));
    assert_eq!(app.run("options.wheelSpeed", json!({"percent": 0})), Ok(json!({"percent": 5})));
    assert!(app.run("options.wheelSpeed", json!({})).is_err());
    assert_eq!(app.run("options.wheelAcceleration", json!({"gain": 6})), Ok(json!({"gain": 6})));
    assert_eq!(app.run("options.wheelAcceleration", json!({"gain": 0})), Ok(json!({"gain": 1})));
    assert_eq!(app.run("options.wheelAcceleration", json!({"gain": 999})), Ok(json!({"gain": 20})));
    assert!(app.run("options.wheelAcceleration", json!({"gain": "fast"})).is_err());
    let saved = serde_json::to_value(&app.ui).unwrap();
    assert_eq!((saved["wheelSpeed"].clone(), saved["wheelAcceleration"].clone()), (json!(5), json!(20)));
    // A hand-edited file: a value of the wrong kind or out of range costs nothing else.
    let read: UiState =
        serde_json::from_value(json!({"wheelSpeed": "fast", "wheelAcceleration": -3, "glassOpacity": 1.0e9, "tab": "Insert"})).unwrap();
    assert_eq!((read.wheel_speed, read.wheel_acceleration, read.glass_opacity, read.tab.as_str()), (100, 1, 100, "Insert"));
}

#[test]
fn a_wheel_step_scrolls_in_proportion_to_the_speed_and_a_touchpad_is_left_alone() {
    let ctx = egui::Context::default();
    let base = egui::InputOptions::default().line_scroll_speed;
    let mut app = SlideApp::new(Session::with_new(), Services::default());
    assert_eq!(line_speed(&mut app, &ctx, 1.0, vec![wheel(egui::MouseWheelUnit::Line, 1.0)]), base);
    assert_eq!(app::wheel_flick_scale(&ctx), 1.0);
    app.ui.wheel_speed = 50;
    assert!((line_speed(&mut app, &ctx, 2.0, vec![wheel(egui::MouseWheelUnit::Line, 1.0)]) - base * 0.5).abs() < 1e-3);
    // The slide show reads a page flick as it does at the plain speed.
    assert!((app::wheel_flick_scale(&ctx) - 2.0).abs() < 1e-3);
    // A touchpad's own scroll is in points: nothing is scaled for it while it scrolls.
    let _ = line_speed(&mut app, &ctx, 3.0, vec![wheel(egui::MouseWheelUnit::Point, 12.0)]);
    assert_eq!(app::wheel_flick_scale(&ctx), 1.0);
    let _ = line_speed(&mut app, &ctx, 4.0, vec![]);
    assert!((app::wheel_flick_scale(&ctx) - 2.0).abs() < 1e-3, "the touchpad stopped a second ago");
}

#[test]
fn a_fast_turn_scrolls_further_with_acceleration_and_a_slow_one_does_not() {
    let ctx = egui::Context::default();
    let base = egui::InputOptions::default().line_scroll_speed;
    let mut app = SlideApp::new(Session::with_new(), Services::default());
    app.ui.wheel_acceleration = 6;
    // One detent a second: the plain speed.
    for n in 0..4 {
        let speed = line_speed(&mut app, &ctx, 10.0 + f64::from(n), vec![wheel(egui::MouseWheelUnit::Line, 1.0)]);
        assert!((speed - base).abs() < 1e-3, "a slow turn is not accelerated: {speed}");
    }
    // A spin: two lines a frame at 60 frames a second is far past the fast pace.
    let mut speed = base;
    for n in 0..30 {
        speed = line_speed(&mut app, &ctx, 20.0 + f64::from(n) / 60.0, vec![wheel(egui::MouseWheelUnit::Line, -2.0)]);
    }
    assert!((speed - base * 6.0).abs() < 1e-2, "the fastest turn scrolls six times as far: {speed}");
    // It never passes the gain, and it eases back once the wheel rests.
    assert!((line_speed(&mut app, &ctx, 30.0, vec![]) - base).abs() < 1e-3);
    // Off: the same spin scrolls at the plain speed.
    app.ui.wheel_acceleration = 1;
    for n in 0..30 {
        speed = line_speed(&mut app, &ctx, 40.0 + f64::from(n) / 60.0, vec![wheel(egui::MouseWheelUnit::Line, -2.0)]);
    }
    assert!((speed - base).abs() < 1e-3);
}

#[test]
fn the_wheel_gain_eases_in_with_the_pace() {
    assert_eq!(WheelPace::gain(0.0, 6.0), 1.0);
    assert_eq!(WheelPace::gain(WheelPace::SLOW, 6.0), 1.0);
    assert_eq!(WheelPace::gain(WheelPace::FAST, 6.0), 6.0);
    assert_eq!(WheelPace::gain(1.0e9, 6.0), 6.0);
    let mid = WheelPace::gain((WheelPace::SLOW + WheelPace::FAST) / 2.0, 6.0);
    assert!((mid - 3.5).abs() < 1e-4, "{mid}");
    assert_eq!(WheelPace::gain(f32::NAN, 6.0), 1.0);
    assert_eq!(WheelPace::gain(20.0, 1.0), 1.0);
    let mut pace = WheelPace::default();
    pace.turned(1.0, f32::NAN);
    pace.turned(f64::NAN, 1.0);
    pace.turned(1.0, -1.0);
    assert_eq!(pace.lines_per_second(1.0), 0.0, "what is not a turn is not counted");
}

#[test]
fn the_click_helper_reaches_the_title_bar() {
    // The dark mode toggle beside the close button still answers a click in the macOS style: the
    // close button took its own place and did not cover a neighbour.
    let mut h = harness(|app| app.ui.mac_style = true);
    let at = h.get_by_label("Light/Dark appearance").rect().center();
    click(&mut h, at);
    assert_eq!(h.state().ui.brightness, theme::Brightness::Dark);
}

#[test]
fn preferences_offers_the_interface_style_and_restores_it_on_cancel() {
    let mut h = harness(|_| {});
    h.state_mut().run("app.dialog", json!({"id": "preferences"})).unwrap();
    h.run_steps(4);
    // Every control has an accessible name (the harness checks), and each applies as it changes.
    h.get_by_label("macOS style interface").click();
    h.run_steps(3);
    assert!(h.state().ui.mac_style);
    h.get_by_label("macOS style icons").click();
    h.run_steps(3);
    assert!(h.state().ui.mac_icons);
    h.get_by_label("Translucent title area").click();
    h.run_steps(3);
    assert!(h.state().ui.glass_top);
    // The window was created opaque: the dialog says when the change shows.
    let _ = h.get_by_label_contains("the next time DeckCraft starts");
    h.state_mut().run("options.wheelSpeed", json!({"percent": 50})).unwrap();
    h.state_mut().run("options.wheelAcceleration", json!({"gain": 6})).unwrap();
    h.run_steps(2);
    h.get_by_label("Cancel").click();
    h.run_steps(4);
    let ui = &h.state().ui;
    assert_eq!(
        (ui.mac_style, ui.mac_icons, ui.glass_top, ui.wheel_speed, ui.wheel_acceleration),
        (false, false, false, 100, 1),
        "Cancel puts back what the dialog changed"
    );
}

#[test]
fn the_web_build_has_the_macos_style_by_default_and_no_window_button() {
    // The defaults of this build: the desktop app's are the plain interface, in a window.
    assert_eq!(MAC_STYLE_DEFAULT, cfg!(target_arch = "wasm32"));
    assert_eq!(HOST_WINDOW, cfg!(not(target_arch = "wasm32")));
    assert_eq!(UiState::default().mac_style, MAC_STYLE_DEFAULT);
    assert_eq!(serde_json::from_value::<UiState>(json!({})).unwrap().mac_style, MAC_STYLE_DEFAULT);
    // Whatever the style's default, its icons and the translucent title area stay off.
    assert!(!UiState::default().mac_icons && !UiState::default().glass_top);
    // The close button is drawn only where there is a window DeckCraft owns the title bar of.
    let button = ribbon::draws_close_button;
    assert!(button(true, false, true), "the desktop app in the macOS style");
    assert!(!button(true, false, false), "the web: a page has no window to close");
    assert!(!button(true, true, true), "macOS: AppKit draws the window buttons");
    assert!(!button(false, false, true), "the plain interface");
}
