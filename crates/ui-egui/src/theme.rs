//! Design tokens (light, PowerPoint-like; and dark) and fonts for the UI.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Brightness {
    #[default]
    Light,
    Dark,
}

/// Every colour the chrome uses.
#[derive(Clone, Copy, Debug)]
pub struct Tokens {
    pub dark: bool,
    /// The macOS style interface preference is on (see [`set_mac_style`]).
    pub mac: bool,
    /// The macOS style interface draws its own icons (see [`set_mac_icons`]): one-colour outlines
    /// in place of DeckCraft's drawings. Never set without [`Tokens::mac`].
    pub mac_icons: bool,
    /// The title area is translucent (see [`set_glass`]): [`Tokens::top_fill`] lets the desktop
    /// behind the window show through.
    pub glass: bool,
    /// The alpha of that tint (see [`set_glass`]).
    pub glass_alpha: u8,
    /// Window background (title bar, tab row, side panes).
    pub chrome: Color32,
    /// The ribbon card and popovers.
    pub card: Color32,
    pub card_border: Color32,
    /// Text fields. They have no outline, so the fill alone must set them apart from the card.
    pub text_field: Color32,
    /// Canvas around the slide.
    pub canvas: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub text_faint: Color32,
    pub border: Color32,
    pub separator: Color32,
    pub hover: Color32,
    pub pressed: Color32,
    pub selected: Color32,
    /// DeckCraft's accent (tabs underline, selected thumbnail, primary buttons).
    pub accent: Color32,
    pub accent_text: Color32,
    pub contextual: Color32,
    pub selection: Color32,
    pub handle_fill: Color32,
    pub handle_stroke: Color32,
    pub guide: Color32,
    pub caret: Color32,
    pub text_selection: Color32,
    pub field_bg: Color32,
    /// Unchecked checkbox and radio boxes and slider rails, drawn without an outline, so they
    /// must stand apart from the card and the chrome.
    pub control: Color32,
    /// [`Tokens::control`] under the pointer and pressed: a step darker each in light mode.
    pub control_hover: Color32,
    pub control_pressed: Color32,
    pub shadow: Color32,
}

impl Tokens {
    pub fn light() -> Self {
        Tokens {
            dark: false,
            mac: false,
            mac_icons: false,
            glass: false,
            glass_alpha: 230,
            chrome: Color32::from_rgb(0xF5, 0xF5, 0xF5),
            card: Color32::WHITE,
            card_border: Color32::from_rgb(0xE3, 0xE3, 0xE3),
            text_field: Color32::from_rgb(0xEB, 0xEB, 0xEB),
            canvas: Color32::from_rgb(0xF0, 0xF0, 0xF0),
            text: Color32::from_rgb(0x24, 0x24, 0x24),
            text_dim: Color32::from_rgb(0x5C, 0x5C, 0x5C),
            text_faint: Color32::from_rgb(0x99, 0x99, 0x99),
            border: Color32::from_rgb(0xD6, 0xD6, 0xD6),
            separator: Color32::from_rgb(0xE1, 0xE1, 0xE1),
            hover: Color32::from_rgb(0xEB, 0xEB, 0xEB),
            pressed: Color32::from_rgb(0xDE, 0xDE, 0xDE),
            selected: Color32::from_rgb(0xE6, 0xE6, 0xE6),
            accent: Color32::from_rgb(0xD9, 0x5A, 0x1A),
            accent_text: Color32::WHITE,
            contextual: Color32::from_rgb(0xC2, 0x4E, 0x14),
            selection: Color32::from_rgb(0x7A, 0x7A, 0x7A),
            handle_fill: Color32::WHITE,
            handle_stroke: Color32::from_rgb(0x6E, 0x6E, 0x6E),
            guide: Color32::from_rgb(0xE8, 0x5D, 0x2A),
            caret: Color32::BLACK,
            text_selection: Color32::from_rgba_unmultiplied(0x5A, 0x8F, 0xE0, 90),
            field_bg: Color32::WHITE,
            control: Color32::from_rgb(0xD6, 0xD6, 0xD6),
            control_hover: Color32::from_rgb(0xC8, 0xC8, 0xC8),
            control_pressed: Color32::from_rgb(0xBC, 0xBC, 0xBC),
            shadow: Color32::from_black_alpha(28),
        }
    }
    pub fn dark() -> Self {
        Tokens {
            dark: true,
            mac: false,
            mac_icons: false,
            glass: false,
            glass_alpha: 230,
            chrome: Color32::from_rgb(0x26, 0x26, 0x26),
            card: Color32::from_rgb(0x33, 0x33, 0x33),
            card_border: Color32::from_rgb(0x44, 0x44, 0x44),
            text_field: Color32::from_rgb(0x2A, 0x2A, 0x2A),
            canvas: Color32::from_rgb(0x1E, 0x1E, 0x1E),
            text: Color32::from_rgb(0xEE, 0xEE, 0xEE),
            text_dim: Color32::from_rgb(0xBB, 0xBB, 0xBB),
            text_faint: Color32::from_rgb(0x88, 0x88, 0x88),
            border: Color32::from_rgb(0x4A, 0x4A, 0x4A),
            separator: Color32::from_rgb(0x48, 0x48, 0x48),
            hover: Color32::from_rgb(0x40, 0x40, 0x40),
            pressed: Color32::from_rgb(0x4C, 0x4C, 0x4C),
            selected: Color32::from_rgb(0x47, 0x47, 0x47),
            accent: Color32::from_rgb(0xF2, 0x6B, 0x1D),
            accent_text: Color32::WHITE,
            contextual: Color32::from_rgb(0xF5, 0x8A, 0x4B),
            selection: Color32::from_rgb(0xAA, 0xAA, 0xAA),
            handle_fill: Color32::WHITE,
            handle_stroke: Color32::from_rgb(0x6E, 0x6E, 0x6E),
            guide: Color32::from_rgb(0xF2, 0x8A, 0x4B),
            caret: Color32::BLACK,
            text_selection: Color32::from_rgba_unmultiplied(0x5A, 0x8F, 0xE0, 90),
            field_bg: Color32::from_rgb(0x2A, 0x2A, 0x2A),
            control: Color32::from_rgb(0x2A, 0x2A, 0x2A),
            control_hover: Color32::from_rgb(0x40, 0x40, 0x40),
            control_pressed: Color32::from_rgb(0x4C, 0x4C, 0x4C),
            shadow: Color32::from_black_alpha(90),
        }
    }
    pub fn for_brightness(b: Brightness) -> Self {
        match b {
            Brightness::Light => Self::light(),
            Brightness::Dark => Self::dark(),
        }
    }
    pub fn get(ctx: &egui::Context) -> Self {
        let t = if ctx.global_style().visuals.dark_mode { Self::dark() } else { Self::light() };
        let t = if mac_style(ctx) { Tokens { mac_icons: mac_icons(ctx), ..t.with_mac_style() } } else { t };
        match glass_alpha(ctx) {
            Some(glass_alpha) => Tokens { glass: true, glass_alpha, ..t },
            None => t,
        }
    }

    /// These tokens with the macOS style interface: menus and pop-ups sit on the window material
    /// and the lines between the bars are hairlines.
    pub fn with_mac_style(mut self) -> Tokens {
        self.mac = true;
        self.card_border = if self.dark { Color32::from_rgb(0x3C, 0x3C, 0x3C) } else { Color32::from_rgb(0xEA, 0xEA, 0xEA) };
        self.separator = if self.dark { Color32::from_rgb(0x3E, 0x3E, 0x3E) } else { Color32::from_rgb(0xEA, 0xEA, 0xEA) };
        self
    }

    /// The colour of menus and pop-up lists: the card, or in the macOS style interface the window
    /// material.
    pub fn menu_bg(&self) -> Color32 {
        match (self.mac, self.dark) {
            (false, _) => self.card,
            (true, true) => Color32::from_rgb(0x2B, 0x2B, 0x2B),
            (true, false) => Color32::from_rgb(0xF4, 0xF4, 0xF4),
        }
    }

    /// The fill of the title bar and of the strip the ribbon tabs and card sit on: the window
    /// colour, or with the translucent title area a tint of it that lets the desktop behind show
    /// through.
    pub fn top_fill(&self) -> Color32 {
        if !self.glass {
            return self.chrome;
        }
        let [r, g, b, _] = self.chrome.to_array();
        Color32::from_rgba_unmultiplied(r, g, b, self.glass_alpha)
    }
}

/// The translucent title area's opacity in percent when the preference does not say (see
/// [`set_glass`]): a light veil, most of the window colour.
pub const GLASS_OPACITY_DEFAULT: u8 = 90;
/// The least opacity the translucent title area takes: below it the title and the tabs stop
/// reading over a busy desktop.
pub const GLASS_OPACITY_MIN: u8 = 40;

fn glass_id() -> egui::Id {
    egui::Id::unique("deckcraft.glass")
}

/// The alpha of the translucent title area's tint in this context, when it is translucent (see
/// [`set_glass`]).
pub fn glass_alpha(ctx: &egui::Context) -> Option<u8> {
    ctx.data(|d| d.get_temp::<u8>(glass_id())).filter(|a| *a > 0)
}

/// Whether the title area is translucent in this context (see [`set_glass`]).
pub fn glass(ctx: &egui::Context) -> bool {
    glass_alpha(ctx).is_some()
}

/// Records the tint of the translucent title area, for [`Tokens::get`]: `Some(opacity)` in
/// percent when the preference is on and the window has a transparent surface to show through,
/// `None` when the title area is opaque.
pub fn set_glass(ctx: &egui::Context, opacity: Option<u8>) {
    let alpha = glass_alpha_of(opacity).unwrap_or(0);
    ctx.data_mut(|d| d.insert_temp(glass_id(), alpha));
}

/// The alpha [`set_glass`] records for `opacity` in percent: `None` for an opaque title area.
pub fn glass_alpha_of(opacity: Option<u8>) -> Option<u8> {
    opacity.map(|p| {
        let p = u32::from(p.clamp(GLASS_OPACITY_MIN, 100));
        // Never fully clear, and at 100 % fully opaque.
        ((p * 255 + 50) / 100) as u8
    })
}

fn mac_style_id() -> egui::Id {
    egui::Id::unique("deckcraft.mac_style")
}

/// Whether the macOS style interface is on in this context (see [`set_mac_style`]).
pub fn mac_style(ctx: &egui::Context) -> bool {
    ctx.data(|d| d.get_temp::<bool>(mac_style_id())).unwrap_or(false)
}

/// Records the macOS style interface preference, for [`Tokens::get`], [`apply`], the interface
/// fonts ([`install_fonts_with`]) and the widgets that draw differently with it. Call [`apply`]
/// after changing it.
pub fn set_mac_style(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(mac_style_id(), on));
}

fn mac_icons_id() -> egui::Id {
    egui::Id::unique("deckcraft.mac_icons")
}

/// Whether the macOS style interface draws its own icons in this context: the preference (see
/// [`set_mac_icons`]) and the style itself ([`mac_style`]) are both on. Without it every icon is
/// DeckCraft's own drawing in its own colours, in either interface style.
pub fn mac_icons(ctx: &egui::Context) -> bool {
    mac_style(ctx) && ctx.data(|d| d.get_temp::<bool>(mac_icons_id())).unwrap_or(false)
}

/// Records the macOS style icons preference, for [`Tokens::get`] and the icon painter. It shows
/// only while the macOS style interface is on.
pub fn set_mac_icons(ctx: &egui::Context, on: bool) {
    ctx.data_mut(|d| d.insert_temp(mac_icons_id(), on));
}

/// The highlight of the item under the pointer in a macOS style menu or list, and of the keyboard
/// focus there: the system blue, the same in both themes.
pub const MAC_HIGHLIGHT: Color32 = Color32::from_rgb(0x00, 0x88, 0xFF);
/// Text on [`MAC_HIGHLIGHT`].
pub const ON_MAC_HIGHLIGHT: Color32 = Color32::WHITE;

/// The style of a macOS style menu or pop-up list, on top of egui's menu style: roomy rows, and
/// the row under the pointer filled with [`MAC_HIGHLIGHT`] in a rounded bar.
pub fn mac_menu_style(style: &mut egui::Style) {
    egui::containers::menu::menu_style(style);
    style.spacing.button_padding = egui::vec2(9.0, 3.0);
    style.spacing.item_spacing = egui::vec2(6.0, 1.0);
    style.spacing.menu_margin = egui::Margin::same(5);
    let dark = style.visuals.dark_mode;
    let w = &mut style.visuals.widgets;
    let radius = CornerRadius::same(5);
    for state in [&mut w.hovered, &mut w.active, &mut w.open] {
        state.weak_bg_fill = MAC_HIGHLIGHT;
        state.bg_fill = MAC_HIGHLIGHT;
        state.bg_stroke = Stroke::NONE;
        state.fg_stroke = Stroke::new(1.0, ON_MAC_HIGHLIGHT);
        state.corner_radius = radius;
        state.expansion = 0.0;
    }
    w.inactive.corner_radius = radius;
    w.inactive.expansion = 0.0;
    w.noninteractive.bg_stroke = Stroke::new(1.0, if dark { Color32::from_white_alpha(22) } else { Color32::from_black_alpha(22) });
    // The interface sets one text colour for everything; on the highlight the text is white, so
    // a menu's own widgets follow their state's colour instead.
    style.visuals.override_text_color = None;
    let ink = if dark { Color32::from_rgb(0xEE, 0xEE, 0xEE) } else { Color32::from_rgb(0x24, 0x24, 0x24) };
    w.inactive.fg_stroke = Stroke::new(1.0, ink);
    w.noninteractive.fg_stroke = Stroke::new(1.0, ink);
    // The chosen entry of a list is marked quietly; the highlight belongs to the pointer.
    style.visuals.selection.bg_fill = if dark { Color32::from_white_alpha(28) } else { Color32::from_black_alpha(20) };
    style.visuals.selection.stroke = Stroke::new(1.0, ink);
}

/// [`mac_menu_style`] when the macOS style interface is on, and egui's own menu style otherwise:
/// the style of every menu and pop-up list (see [`crate::widgets::menu`]).
pub fn menu_style_for(ctx: &egui::Context) -> fn(&mut egui::Style) {
    if mac_style(ctx) { mac_menu_style } else { egui::containers::menu::menu_style }
}

/// Inside a menu whose pop-up was made by egui itself (a context menu): gives its contents the
/// macOS style menu look when that interface is on.
pub fn in_menu(ui: &mut egui::Ui) {
    if mac_style(ui.ctx()) {
        mac_menu_style(ui.style_mut());
    }
}

/// Whether `ui` draws a row of a macOS style menu: its custom-painted rows then take the
/// highlight under the pointer (see [`MAC_HIGHLIGHT`]).
pub fn mac_menu_row(ui: &egui::Ui) -> bool {
    mac_style(ui.ctx()) && egui::containers::menu::is_in_menu(ui)
}

/// The macOS style over visuals `v` of a theme: rounder controls and menus, a hairline around
/// pop-ups with a soft deep shadow, and the system blue for the text selection and focus ring.
fn mac_visuals(v: &mut Visuals, t: &Tokens) {
    let hairline = if t.dark { Color32::from_white_alpha(38) } else { Color32::from_black_alpha(40) };
    v.window_fill = t.menu_bg();
    v.window_stroke = Stroke::new(1.0, hairline);
    v.window_corner_radius = CornerRadius::same(12);
    v.menu_corner_radius = CornerRadius::same(9);
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(if t.dark { 130 } else { 60 }) };
    v.window_shadow = egui::epaint::Shadow { offset: [0, 14], blur: 40, spread: 0, color: Color32::from_black_alpha(if t.dark { 150 } else { 70 }) };
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(6);
    }
    // The lines between the title bar, ribbon and slide area: quiet, as hairlines are.
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.separator);
    v.selection.bg_fill = if t.dark { Color32::from_rgb(0x1F, 0x4F, 0x80) } else { Color32::from_rgb(0xB5, 0xD7, 0xFF) };
    v.selection.stroke = Stroke::new(1.5, MAC_HIGHLIGHT);
}

/// Sets the heading font and returns the one it replaced.
fn swap_heading_font(ctx: &egui::Context, font: egui::FontId) -> egui::FontId {
    let before = ctx.global_style().text_styles.get(&egui::TextStyle::Heading).cloned().unwrap_or_else(|| egui::FontId::proportional(18.0));
    ctx.global_style_mut(|s| {
        s.text_styles.insert(egui::TextStyle::Heading, font.clone());
    });
    before
}

/// The font size of a dialog's title in the macOS style interface.
pub const MAC_DIALOG_TITLE: f32 = 13.5;

/// A dialog's title: in the macOS style interface, at the size of a label rather than a heading.
pub fn dialog_title(ctx: &egui::Context, title: impl Into<String>) -> egui::RichText {
    let title = egui::RichText::new(title);
    if mac_style(ctx) { title.font(bold(MAC_DIALOG_TITLE)) } else { title }
}

/// Lowers the title bar of the window laid out next, in the macOS style interface: egui sizes a
/// title bar by the heading font, whatever font the title itself has. Returns the heading font to
/// hand to [`keep_heading_font`] inside the window and to [`restore_title_bar`] after it.
pub fn lower_title_bar(ctx: &egui::Context) -> Option<egui::FontId> {
    mac_style(ctx).then(|| swap_heading_font(ctx, bold(MAC_DIALOG_TITLE)))
}

/// Inside a window with a lowered title bar: headings in its contents keep their size.
pub fn keep_heading_font(ui: &mut egui::Ui, heading: Option<&egui::FontId>) {
    if let Some(heading) = heading {
        ui.style_mut().text_styles.insert(egui::TextStyle::Heading, heading.clone());
    }
}

/// Puts back the heading font [`lower_title_bar`] replaced.
pub fn restore_title_bar(ctx: &egui::Context, heading: Option<egui::FontId>) {
    if let Some(heading) = heading {
        swap_heading_font(ctx, heading);
    }
}

/// Apply tokens to egui's style, in the interface style of the context (see [`set_mac_style`]).
pub fn apply(ctx: &egui::Context, t: &Tokens) {
    let mac = mac_style(ctx);
    let t = &if mac { t.with_mac_style() } else { *t };
    let mut v = if t.dark { Visuals::dark() } else { Visuals::light() };
    v.panel_fill = t.chrome;
    v.window_fill = t.card;
    v.extreme_bg_color = t.field_bg;
    v.text_edit_bg_color = Some(t.text_field);
    v.faint_bg_color = t.hover;
    v.window_stroke = Stroke::new(1.0, t.card_border);
    v.window_corner_radius = CornerRadius::same(10);
    v.menu_corner_radius = CornerRadius::same(8);
    v.selection.bg_fill = t.accent.gamma_multiply(0.85);
    v.selection.stroke = Stroke::new(1.0, t.accent_text);
    v.hyperlink_color = t.accent;
    v.override_text_color = Some(t.text);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
        w.corner_radius = CornerRadius::same(5);
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, t.separator);
    v.widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    v.widgets.inactive.bg_fill = t.control;
    v.widgets.inactive.bg_stroke = Stroke::NONE;
    v.widgets.hovered.weak_bg_fill = t.hover;
    v.widgets.hovered.bg_fill = t.control_hover;
    v.widgets.hovered.bg_stroke = Stroke::NONE;
    v.widgets.active.weak_bg_fill = t.pressed;
    v.widgets.active.bg_fill = t.control_pressed;
    v.widgets.open.weak_bg_fill = t.pressed;
    v.window_shadow = egui::epaint::Shadow { offset: [0, 4], blur: 18, spread: 0, color: t.shadow };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 3], blur: 12, spread: 0, color: t.shadow };
    if mac {
        mac_visuals(&mut v, t);
    }
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(6.0, 4.0);
        s.spacing.button_padding = egui::vec2(6.0, 3.0);
        s.spacing.interact_size.y = 22.0;
        s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(13.0));
        s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(13.0));
        s.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
        s.text_styles.insert(egui::TextStyle::Heading, egui::FontId::proportional(18.0));
    });
}

/// UI fonts: Inter (from craft-fonts) when embedded, a Japanese UI face for CJK, then egui's.
pub fn install_fonts(ctx: &egui::Context) {
    install_fonts_with(ctx, &[]);
}

/// [`install_fonts`], with `extra` faces from the font database after every interface font: the
/// installed or embedded faces that draw text the interface faces lack (Hangul, Simplified
/// Chinese, Devanagari…, #101). See [`crate::uifonts`].
pub fn install_fonts_with(ctx: &egui::Context, extra: &[std::sync::Arc<deckcraft_fonts::FontFace>]) {
    let mut defs = font_definitions(extra);
    // The macOS style interface is set in the San Francisco faces the user installed, when there
    // are any: they lead the interface families, and every other face stays behind them.
    if mac_style(ctx) {
        lead_with_san_francisco(&mut defs, &deckcraft_fonts::system_font_dirs());
    }
    ctx.set_fonts(defs);
}

/// The San Francisco files for the interface's regular and bold families, most preferred first:
/// the text cut, then the display cut and, for the regular weight, the variable font.
const SAN_FRANCISCO: [(&str, &[&str]); 2] = [
    ("regular", &["SF-Pro-Text-Regular.otf", "SF-Pro-Display-Regular.otf", "SF-Pro.ttf"]),
    ("bold", &["SF-Pro-Text-Semibold.otf", "SF-Pro-Text-Bold.otf", "SF-Pro-Display-Semibold.otf", "SF-Pro-Display-Bold.otf"]),
];

/// A font file larger than this is not an interface face.
const MAX_SAN_FRANCISCO_BYTES: u64 = 64 << 20;

/// Where `files` are in the font folders `dirs` or one folder below them (packages and manual
/// installs keep a family in a folder of its own), in the order of `files`. DeckCraft never
/// ships these faces: they are read only where the user installed them.
pub(crate) fn installed_in(dirs: &[std::path::PathBuf], files: &[&str]) -> Vec<std::path::PathBuf> {
    let mut folders: Vec<std::path::PathBuf> = Vec::new();
    for dir in dirs {
        folders.push(dir.clone());
        let Ok(entries) = std::fs::read_dir(dir) else { continue };
        // A font folder holds a few dozen families; the cap is against a pathological one.
        let mut below: Vec<std::path::PathBuf> = entries.flatten().map(|e| e.path()).filter(|p| p.is_dir()).take(4096).collect();
        below.sort();
        folders.extend(below);
    }
    let mut found = Vec::new();
    for file in files {
        found.extend(folders.iter().map(|f| f.join(file)).filter(|p| p.is_file()));
    }
    found
}

/// Puts the user's San Francisco faces found in `dirs` first in the interface families of
/// `defs`: the regular weight in the proportional family, the semibold in the bold one. A family
/// with no such file installed is left as it is.
pub(crate) fn lead_with_san_francisco(defs: &mut FontDefinitions, dirs: &[std::path::PathBuf]) {
    for (weight, files) in SAN_FRANCISCO {
        let Some(bytes) = installed_in(dirs, files).into_iter().find_map(|p| {
            let small = std::fs::metadata(&p).is_ok_and(|m| m.len() <= MAX_SAN_FRANCISCO_BYTES);
            std::fs::read(&p).ok().filter(|b| small && font_parses(b))
        }) else {
            continue;
        };
        let name = format!("san-francisco-{weight}");
        defs.font_data.insert(name.clone(), std::sync::Arc::new(FontData::from_owned(bytes)));
        let family = if weight == "bold" { FontFamily::Name("bold".into()) } else { FontFamily::Proportional };
        defs.families.entry(family).or_default().insert(0, name);
    }
}

/// Whether `bytes` are a font egui can load: one it cannot parse would stop the interface from
/// drawing at all, so such a file is passed over.
fn font_parses(bytes: &[u8]) -> bool {
    use skrifa::MetadataProvider as _;
    skrifa::FontRef::from_index(bytes, 0).is_ok_and(|font| font.charmap().has_map())
}

/// The interface font definitions; see [`install_fonts_with`].
pub fn font_definitions(extra: &[std::sync::Arc<deckcraft_fonts::FontFace>]) -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    let mut names = vec![];
    for (i, f) in deckcraft_fonts::CRAFT_FONTS.iter().enumerate() {
        let wanted = (f.family == "Inter" && (f.style == "Regular" || f.style == "SemiBold" || f.style == "Bold"))
            || (f.family == "BIZ UDPGothic" && f.style == "Regular")
            // Exact craft-fonts family names: the Korean face is "NanumGothic" (no space), and
            // the symbol faces are "Noto Sans Symbols" / "Noto Sans Symbols 2". A near-miss here
            // would leave Hangul and the ◉ laser toggle without a glyph. Hebrew backs the
            // Language dialog's native "עברית" label where no system font supplies it.
            || matches!(f.family, "Noto Sans Arabic" | "Noto Sans Hebrew" | "NanumGothic" | "Noto Sans Symbols" | "Noto Sans Symbols 2")
            // This opt-in native face follows the existing families. Keep per-character
            // fallback and Latin metrics; no Chinese payload enters the wasm allowlist.
            || (cfg!(not(target_arch = "wasm32")) && f.family == "LXGW WenKai Lite" && f.style == "Regular");
        if !wanted {
            continue;
        }
        let name = format!("craft-{i}-{}-{}", f.family, f.style);
        defs.font_data.insert(name.clone(), std::sync::Arc::new(FontData::from_static(f.bytes)));
        names.push((f.family, f.style, name));
    }
    let regular: Vec<String> = names.iter().filter(|(fam, st, _)| !(*fam == "Inter" && *st != "Regular")).map(|(_, _, n)| n.clone()).collect();
    if let Some(list) = defs.families.get_mut(&FontFamily::Proportional) {
        for (k, n) in regular.iter().enumerate() {
            list.insert(k, n.clone());
        }
    }
    // A bold family for headings and selected tabs.
    let mut bold: Vec<String> = names.iter().filter(|(fam, st, _)| *fam == "Inter" && *st == "SemiBold").map(|(_, _, n)| n.clone()).collect();
    bold.extend(defs.families.get(&FontFamily::Proportional).cloned().unwrap_or_default());
    defs.families.insert(FontFamily::Name("bold".into()), bold);
    // Hack is already bundled for Monospace and covers the interface's arrows and triangles.
    // Keep it after every proportional face so ordinary text metrics stay unchanged.
    if defs.font_data.contains_key("Hack") {
        for chain in defs.families.values_mut() {
            if !chain.iter().any(|name| name == "Hack") {
                chain.push("Hack".into());
            }
        }
    }
    add_fallback_faces(&mut defs, extra);
    // The Japanese interface face (the first one when Inter isn't embedded) hints its en and em
    // dashes, bars thinner than a pixel, down to nothing, so they drew as gaps in interface text;
    // unhinted, they draw.
    for (name, d) in defs.font_data.iter_mut() {
        if name.contains("BIZ UDPGothic") {
            let mut data = (**d).clone();
            data.tweak.hinting = Some(false);
            *d = std::sync::Arc::new(data);
        }
    }
    defs
}

/// Add `faces` after every other font of each interface family (the last fallbacks).
pub fn add_fallback_faces(defs: &mut FontDefinitions, faces: &[std::sync::Arc<deckcraft_fonts::FontFace>]) {
    for f in faces {
        let name = format!("fallback {} {} {}", f.family, f.style, f.id());
        if defs.font_data.contains_key(&name) {
            continue;
        }
        let mut data = FontData::from_owned(f.data().to_vec());
        data.index = f.index();
        defs.font_data.insert(name.clone(), std::sync::Arc::new(data));
        for list in defs.families.values_mut() {
            list.push(name.clone());
        }
    }
}

pub fn bold(size: f32) -> egui::FontId {
    egui::FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn font(size: f32) -> egui::FontId {
    egui::FontId::proportional(size)
}

pub fn to_color32(c: deckcraft_color::Rgba) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r, c.g, c.b, c.a)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each character of `text` laid out in the interface fonts at interface sizes, and whether it
    /// has ink (a glyph image).
    fn drawn(text: &str) -> Vec<(char, f32, bool)> {
        let ctx = egui::Context::default();
        // A replacement glyph also gets a nonempty atlas rectangle. Fail before layout when no
        // font can draw a character, so `uv_rect` cannot mistake tofu for real ink.
        ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Panic);
        ctx.set_fonts(super::font_definitions(&[]));
        let mut o = ctx.run_ui(Default::default(), |_| {});
        o.textures_delta.clear();
        let mut out = vec![];
        ctx.fonts_mut(|f| {
            for size in [11.0, 12.0, 13.0, 16.0] {
                for family in [egui::FontFamily::Proportional, egui::FontFamily::Name("bold".into())] {
                    let font = egui::FontId::new(size, family);
                    for c in text.chars() {
                        assert!(f.has_glyph(&font, c), "no font supplies {c:?} at {size} px in {font:?}");
                    }
                    let g = f.layout_no_wrap(text.to_string(), font, egui::Color32::WHITE);
                    for gl in g.rows.iter().flat_map(|r| &r.glyphs) {
                        out.push((gl.chr, size, gl.uv_rect.size.x > 0.0 && gl.uv_rect.size.y > 0.0));
                    }
                }
            }
        });
        let mut o = ctx.run_ui(Default::default(), |_| {});
        o.textures_delta.clear();
        out
    }

    /// The UI font library supplies default text fonts and an explicit monochrome emoji face,
    /// independent of kittest defaults.
    #[test]
    fn the_ui_library_has_default_fonts_and_explicit_monochrome_emoji_for_tests() {
        // `egui`'s `default_fonts` is no longer a default feature and kittest's own dev
        // dependencies do not propagate. This library enables it (and the test build enables
        // `monochrome_emoji_fonts`) explicitly.
        let defs = FontDefinitions::default();
        assert!(defs.font_data.contains_key("Hack"), "default_fonts must be enabled by deckcraft-ui-egui itself");
        assert!(defs.font_data.contains_key("Ubuntu-Light"));
        assert!(defs.font_data.contains_key("NotoEmoji-Regular"), "monochrome_emoji_fonts is an explicit test feature");
        assert!(defs.families.contains_key(&FontFamily::Proportional));
        // The production font policy still owns the UI families: craft faces first, then egui's.
        let ours = super::font_definitions(&[]);
        assert!(ours.families.contains_key(&FontFamily::Name("bold".into())));
        assert!(ours.font_data.contains_key("Hack"));
    }

    /// When the Chinese face is present (required builds guarantee it), exactly one LXGW WenKai
    /// Lite Regular is embedded, and Chinese labels have glyph coverage and ink; builds without the
    /// optional face skip this test.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn native_chinese_fallback_draws_initial_document_labels() {
        let faces: Vec<_> = deckcraft_fonts::CRAFT_FONTS.iter().filter(|f| f.family == "LXGW WenKai Lite").collect();
        if faces.is_empty() {
            assert!(option_env!("CRAFT_FONTS_REQUIRED").is_none(), "required native font input must include the reviewed Chinese fallback");
            eprintln!("optional Chinese input absent: bundled Chinese coverage was not qualified");
            return;
        }
        assert_eq!(faces.len(), 1);
        assert_eq!(faces[0].style, "Regular");
        assert_eq!(faces[0].bytes.len(), 13_949_472);
        let face = skrifa::FontRef::new(faces[0].bytes).unwrap();
        use skrifa::MetadataProvider as _;
        assert!(face.charmap().map('简').is_some(), "the approved fallback supplies the original missing glyph");
        let defs = font_definitions(&[]);
        for family in [FontFamily::Proportional, FontFamily::Name("bold".into())] {
            let chain = &defs.families[&family];
            let chinese = chain.iter().position(|name| name.contains("LXGW WenKai Lite")).unwrap();
            let japanese = chain.iter().position(|name| name.contains("BIZ UDPGothic")).unwrap();
            assert!(japanese < chinese, "retain existing glyph selection and Latin metrics");
            assert_eq!(chain.iter().filter(|name| name.contains("LXGW WenKai Lite")).count(), 1);
        }
        let text = "简体中文演示文稿";
        let ctx = egui::Context::default();
        ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Panic);
        ctx.set_fonts(defs);
        let mut output = ctx.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();
        ctx.fonts_mut(|fonts| {
            for family in [FontFamily::Proportional, FontFamily::Name("bold".into())] {
                let font = egui::FontId::new(13.0, family);
                for c in text.chars() {
                    assert!(fonts.has_glyph(&font, c), "the embedded fallback does not supply {c:?} in {font:?}");
                }
            }
        });
        let ink = drawn(text);
        assert_eq!(ink.len(), text.chars().count() * 4 * 2);
        for (c, size, visible) in ink {
            assert!(visible, "Chinese label {c:?} has no ink at {size} px");
        }
    }

    /// When the face is present (required builds guarantee it), the native Hebrew fallback is exactly
    /// one static Regular Noto Sans Hebrew face with glyph coverage and ink for language labels.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn native_hebrew_fallback_is_one_regular_face_and_draws_language_labels() {
        let faces: Vec<_> = deckcraft_fonts::CRAFT_FONTS.iter().filter(|f| f.family == "Noto Sans Hebrew").collect();
        if faces.is_empty() {
            assert!(option_env!("CRAFT_FONTS_REQUIRED").is_none(), "required native font input must include Noto Sans Hebrew Regular");
            eprintln!("optional font input absent: native Hebrew coverage was not qualified");
            return;
        }
        assert_eq!(faces.len(), 1, "one static face, without variable named instances");
        assert_eq!(faces[0].style, "Regular");
        assert_eq!(faces[0].bytes.len(), 66_156, "use the approved full static Regular face");
        use skrifa::raw::{ReadError, TableProvider};
        let face = skrifa::FontRef::new(faces[0].bytes).unwrap();
        assert_eq!(face.os2().unwrap().us_weight_class(), 400, "the embedded bytes must be Regular, not a renamed Thin face");
        assert!(matches!(face.fvar(), Err(ReadError::TableIsMissing(_))), "embed one static face, not variable named instances");
        let defs = super::font_definitions(&[]);
        let names: Vec<_> = defs.font_data.keys().filter(|name| name.contains("Noto Sans Hebrew")).collect();
        assert_eq!(names.len(), 1);
        for family in [FontFamily::Proportional, FontFamily::Name("bold".into())] {
            assert_eq!(defs.families[&family].iter().filter(|name| *name == names[0]).count(), 1);
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(defs);
        let mut output = ctx.run_ui(Default::default(), |_| {});
        output.textures_delta.clear();
        ctx.fonts_mut(|fonts| {
            for family in [FontFamily::Proportional, FontFamily::Name("bold".into())] {
                let font = egui::FontId::new(13.0, family);
                for c in "עבריתשלוםdeck42".chars() {
                    assert!(fonts.has_glyph(&font, c), "missing language-label glyph {c:?}");
                }
            }
        });
        // This checks ink and coverage only, not bidi ordering or GPOS mark positioning.
        for (c, size, ink) in drawn("עבריתשלוםdeck42") {
            assert!(ink, "{c:?} has no ink at {size} px");
        }
    }

    /// Hebrew fallback preserves logical-order editing in mixed-direction text.
    #[test]
    #[cfg(not(target_arch = "wasm32"))]
    fn native_hebrew_fallback_keeps_mixed_text_editing_in_logical_order() {
        if !deckcraft_fonts::CRAFT_FONTS.iter().any(|f| f.family == "Noto Sans Hebrew") {
            assert!(option_env!("CRAFT_FONTS_REQUIRED").is_none(), "required native Hebrew face is absent");
            return;
        }
        let ctx = egui::Context::default();
        ctx.set_fonts(super::font_definitions(&[]));
        let id = egui::Id::unique("mixed-hebrew-label-edit");
        let mut text = "deck שלום 42".to_owned();
        let frame = |text: &mut String, events: Vec<egui::Event>| {
            let output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(500.0, 100.0))),
                    events,
                    ..Default::default()
                },
                |ui| {
                    ui.memory_mut(|m| m.request_focus(id));
                    ui.add(egui::TextEdit::singleline(text).id(id));
                },
            );
            output.drop_without_applying_deltas();
        };
        frame(&mut text, vec![]);
        // Character offsets remain logical even though the Hebrew glyphs are drawn right-to-left.
        let mut state = egui::TextEdit::load_state(&ctx, id).unwrap();
        state.cursor.set_char_range(Some(egui::text::CCursorRange::one(egui::text::CCursor::new(7))));
        egui::TextEdit::store_state(&ctx, id, state);
        frame(&mut text, vec![egui::Event::Text("א".into())]);
        assert_eq!(text, "deck שלאום 42");
        let state = egui::TextEdit::load_state(&ctx, id).unwrap();
        assert_eq!(state.cursor.char_range().unwrap().primary.index.0, 8);
        frame(
            &mut text,
            vec![egui::Event::Key { key: egui::Key::Backspace, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE }],
        );
        assert_eq!(text, "deck שלום 42");
        ctx.fonts_mut(|fonts| {
            let galley = fonts.layout_no_wrap(text.clone(), egui::FontId::proportional(13.0), egui::Color32::WHITE);
            let row = &galley.rows[0];
            let x = |c| row.glyphs.iter().find(|g| g.chr == c).unwrap().pos.x;
            assert!(x('ש') > x('ל') && x('ל') > x('ו') && x('ו') > x('ם'), "Hebrew paints in visual RTL order");
            assert!(x('4') < x('2'), "the adjacent number keeps its LTR order");
        });
        frame(&mut text, vec![]); // consume the atlas updates from the explicit layout above
    }

    #[test]
    fn light_checkboxes_and_slider_rails_stand_out_from_their_background() {
        // An unchecked checkbox and a slider rail are filled with the inactive widget fill and
        // have no outline, so in light mode they vanished into the white dialog (#766).
        let ctx = egui::Context::default();
        super::apply(&ctx, &super::Tokens::light());
        let v = ctx.global_style().visuals.clone();
        assert_eq!(v.widgets.inactive.bg_stroke, egui::Stroke::NONE, "the test assumes no outline");
        let fill = v.widgets.inactive.bg_fill;
        for (name, bg) in [("dialog", v.window_fill), ("panel", v.panel_fill)] {
            let diff = [fill.r().abs_diff(bg.r()), fill.g().abs_diff(bg.g()), fill.b().abs_diff(bg.b())];
            assert!(diff.iter().all(|d| *d >= 24), "control fill {fill:?} is too close to the {name} background {bg:?}");
        }
        // Hovering and pressing darken the control a step each, as they do buttons.
        let (hovered, active) = (v.widgets.hovered.bg_fill, v.widgets.active.bg_fill);
        assert!(fill.r() > hovered.r() && hovered.r() > active.r(), "idle {fill:?}, hovered {hovered:?}, active {active:?} don't darken in turn");
    }

    #[test]
    fn thin_punctuation_is_drawn_in_interface_text() {
        // En and em dashes (thin bars) were hinted down to nothing in the Japanese interface face,
        // so notes and the outline showed gaps where they were.
        for (c, size, ink) in drawn("\u{2013}\u{2014}-_\u{2026}\u{2022}\u{00b7}\u{2018}\u{2019}\u{201c}\u{201d}=~") {
            assert!(ink, "{c:?} ({:04X}) draws nothing at {size} px", c as u32);
        }
    }
}
