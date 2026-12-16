use super::{Dialog, SlideApp, Value, json, theme};

/// What the Preferences dialog can change, as it was when the dialog opened.
pub(super) fn preferences_snapshot(app: &SlideApp) -> Value {
    json!({
        "dark": app.ui.brightness == theme::Brightness::Dark,
        "uiScale": app.ui.ui_scale,
        "macStyle": app.ui.mac_style,
        "macIcons": app.ui.mac_icons,
        "glassTop": app.ui.glass_top,
        "glassOpacity": app.ui.glass_opacity,
        "wheelSpeed": app.ui.wheel_speed,
        "wheelAcceleration": app.ui.wheel_acceleration,
        "prefs": serde_json::to_value(&app.session.prefs).unwrap_or(Value::Null),
    })
}

/// Puts back the settings the Preferences dialog opened with (Cancel, Esc, the close button).
pub(super) fn restore_preferences(app: &mut SlideApp, d: &Dialog) {
    let Some(before) = d.params.get("before") else { return };
    if let Some(dark) = before.get("dark").and_then(Value::as_bool)
        && dark != (app.ui.brightness == theme::Brightness::Dark)
    {
        let _ = app.run("view.dark", json!({ "on": dark }));
    }
    if let Some(scale) = before.get("uiScale").and_then(Value::as_f64) {
        app.ui.ui_scale = scale as f32;
    }
    if let Some(prefs) = before.get("prefs").and_then(|p| serde_json::from_value(p.clone()).ok()) {
        app.session.prefs = prefs;
    }
    if let Some(on) = before.get("macStyle").and_then(Value::as_bool) {
        app.ui.mac_style = on;
    }
    if let Some(on) = before.get("macIcons").and_then(Value::as_bool) {
        app.ui.mac_icons = on;
    }
    if let Some(on) = before.get("glassTop").and_then(Value::as_bool) {
        app.ui.glass_top = on;
    }
    if let Some(v) = before.get("glassOpacity").and_then(Value::as_f64).and_then(crate::clamp_glass_opacity) {
        app.ui.glass_opacity = v;
    }
    if let Some(v) = before.get("wheelSpeed").and_then(Value::as_f64).and_then(crate::clamp_wheel_speed) {
        app.ui.wheel_speed = v;
    }
    if let Some(v) = before.get("wheelAcceleration").and_then(Value::as_f64).and_then(crate::clamp_wheel_acceleration) {
        app.ui.wheel_acceleration = v;
    }
}

/// The mouse wheel speeds offered in Preferences, in percent.
const WHEEL_SPEEDS: [u16; 12] = [400, 300, 200, 150, 125, 100, 75, 50, 33, 25, 12, 5];

/// The wheel accelerations offered in Preferences: the gain of the fastest turn (1 = off).
const WHEEL_ACCELERATIONS: [u16; 8] = [1, 2, 3, 4, 6, 8, 12, 16];

/// The opacities of the translucent title area offered in Preferences, in percent.
const GLASS_OPACITIES: [u8; 7] = [100, 95, 90, 85, 80, 70, 60];

/// The interface style and mouse wheel controls of the Preferences dialog. Each applies as it
/// changes, through its command.
pub(super) fn interface_preferences(app: &mut SlideApp, ui: &mut egui::Ui) {
    let mut mac = app.ui.mac_style;
    if ui
        .checkbox(&mut mac, "macOS style interface")
        .on_hover_text("A round close button, rounded menus and, where they are installed, the San Francisco fonts")
        .changed()
    {
        let _ = app.run("view.macStyle", json!({"on": mac}));
    }
    // The outline icons belong to the style: the box is only offered with it.
    let mut icons = app.ui.mac_icons;
    let icons_box = egui::Checkbox::new(&mut icons, "macOS style icons");
    if ui
        .add_enabled(app.ui.mac_style, icons_box)
        .on_hover_text("One-colour outline icons in place of DeckCraft's own. Shown while the macOS style interface is on")
        .changed()
    {
        let _ = app.run("view.macIcons", json!({"on": icons}));
    }
    // A page in a browser has no window whose title area could show a desktop behind it.
    if crate::HOST_WINDOW {
        glass_preferences(app, ui);
    }
    ui.horizontal(|ui| {
        // Only stepped wheel events are scaled: a touchpad's own scrolling keeps its speed.
        let label = ui.label("Mouse wheel speed:");
        let current = app.ui.wheel_speed;
        let combo = crate::widgets::combo(ui, "preferences_wheel_speed").width(64.0).selected_text(format!("{current}%")).show_ui(ui, |ui| {
            for v in WHEEL_SPEEDS {
                if ui.selectable_label(v == current, format!("{v}%")).clicked() {
                    let _ = app.run("options.wheelSpeed", json!({"percent": v}));
                }
            }
        });
        let _ = combo.response.labelled_by(label.id);
        // The faster the wheel turns, the further the same turn scrolls.
        let label = ui.label("Acceleration:");
        let current = app.ui.wheel_acceleration;
        let name = |v: u16| if v <= 1 { "Off".to_string() } else { format!("{v}×") };
        let combo = crate::widgets::combo(ui, "preferences_wheel_acceleration").width(56.0).selected_text(name(current)).show_ui(ui, |ui| {
            for v in WHEEL_ACCELERATIONS {
                if ui.selectable_label(v == current, name(v)).clicked() {
                    let _ = app.run("options.wheelAcceleration", json!({"gain": v}));
                }
            }
        });
        let _ = combo.response.labelled_by(label.id);
    });
}

/// The translucent title area's switch and opacity, and when a change shows.
fn glass_preferences(app: &mut SlideApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        let mut glass = app.ui.glass_top;
        // The window gets its transparent surface when it is created.
        if ui
            .checkbox(&mut glass, "Translucent title area")
            .on_hover_text("The desktop shows through the title bar and the ribbon's strip. Takes effect the next time DeckCraft starts")
            .changed()
        {
            let _ = app.run("view.glassTop", json!({"on": glass}));
        }
        let current = app.ui.glass_opacity;
        ui.add_enabled_ui(app.ui.glass_top, |ui| {
            let label = ui.label("Opacity:");
            let combo = crate::widgets::combo(ui, "preferences_glass_opacity").width(64.0).selected_text(format!("{current}%")).show_ui(ui, |ui| {
                for v in GLASS_OPACITIES {
                    if ui.selectable_label(v == current, format!("{v}%")).clicked() {
                        let _ = app.run("view.glassTop", json!({"opacity": v}));
                    }
                }
            });
            let _ = combo.response.labelled_by(label.id);
        });
    });
    if app.ui.glass_top != app.translucent_window {
        ui.label(egui::RichText::new("The title area changes the next time DeckCraft starts.").small());
    }
}
