use super::{Deserialize, LayoutId, MasterId, Serialize, SlideId, Target, qat, theme};

/// The operation the user asked for. Kept with the request so a late completion does not
/// guess a command from the file name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FilePurpose {
    Open,
    Picture,
    Audio,
    Video,
    /// Change Picture: the picture replaces the selected one (`picture.change`).
    ChangePicture,
    /// A drop, or any other purpose: decide from the name and bytes.
    Infer,
}

/// Where in a presentation a file should land. Ids, not indices: slides can move while
/// the browser is still reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FilePlace {
    Slide(SlideId),
    Master(MasterId),
    Layout {
        master: MasterId,
        layout: LayoutId,
    },
    /// The handout or notes master (one per presentation, so no id is needed).
    NotesPage(Target),
    /// The document was open but had no current slide, master or layout.
    Unspecified,
}

pub(crate) struct LocatedPlace {
    pub(crate) target: Target,
    pub(crate) slide: Option<usize>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ViewMode {
    #[default]
    Normal,
    Outline,
    Sorter,
    NotesPage,
    Reading,
}

/// Persisted UI state.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UiState {
    pub brightness: theme::Brightness,
    pub tab: String,
    pub ribbon_collapsed: bool,
    pub view: ViewMode,
    pub notes: bool,
    pub notes_height: f32,
    pub thumbs_width: f32,
    /// Vertical scroll offset of the thumbnail pane, recorded each frame for the control
    /// channel and tests; not persisted.
    #[serde(skip)]
    pub thumbs_scroll: f32,
    /// Open task pane: `format`, `animation`, `selection`, `comments`, `designer`, `background`,
    /// `smartart` (Text Pane).
    pub pane: Option<String>,
    pub pane_width: f32,
    pub ruler: bool,
    pub gridlines: bool,
    /// Slides per page previewed in Handout Master view (1, 2, 3, 4, 6 or 9).
    pub handout_per_page: u8,
    pub guides: bool,
    pub smart_guides: bool,
    /// None = fit to window.
    pub zoom: Option<f32>,
    pub sorter_zoom: f32,
    pub recent: Vec<String>,
    pub presenter_view: bool,
    /// Set Up Slide Show ▸ Keep mouse cursor visible: full-screen shows never hide a still pointer,
    /// for decks with clickable choices (#1445).
    pub show_keep_cursor: bool,
    pub ui_scale: f32,
    /// Format Shape pane: tab (`fill`, `effects`, `size`, `picture`, `text`).
    pub format_tab: String,
    /// The Text Pane's current SmartArt line (Add Shape, Promote and Demote act on it).
    pub smartart_row: usize,
    /// A Text Pane line to focus once it is drawn (after Enter, Tab or Backspace rebuilt the list).
    pub smartart_focus: Option<usize>,
    /// The Text Pane's line drafts, for the SmartArt group they were read from.
    pub smartart_drafts: (u32, Vec<String>),
    pub grayscale: bool,
    /// Comment the Review Previous/Next buttons last landed on: `(slide, index)`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment_focus: Option<(usize, usize)>,
    /// Quick Access Toolbar buttons, left to right.
    pub qat: Vec<qat::QatItem>,
    /// Mouse wheel speed in percent (100 = the toolkit's own step): how far one wheel step
    /// scrolls a list or the zoomed slide. Only stepped ("line") wheel events are scaled, so a
    /// touchpad keeps its own speed. Kept within [`WHEEL_SPEED_MIN`]..=[`WHEEL_SPEED_MAX`]; a
    /// value that is not a number reads as 100.
    #[serde(deserialize_with = "lenient_wheel_speed")]
    pub wheel_speed: u16,
    /// Mouse wheel acceleration: how many times as far the fastest wheel turn scrolls (1 = off,
    /// every turn scrolls the same). The gain eases in with the wheel's pace (see
    /// [`WheelPace`]), so slow turns keep their precision. Kept within
    /// 1..=[`WHEEL_ACCELERATION_MAX`]; a value that is not a number reads as 1.
    #[serde(deserialize_with = "lenient_wheel_acceleration")]
    pub wheel_acceleration: u16,
    /// The macOS style interface: a round close button in the title bar, rounded menus with the
    /// system blue highlight, hairline separators and, where the user installed them, the San
    /// Francisco interface fonts. Off by default in the desktop app and on by default on the web
    /// (see [`MAC_STYLE_DEFAULT`]).
    pub mac_style: bool,
    /// The macOS style interface draws one-colour outline icons in place of DeckCraft's own
    /// drawings. It shows only while [`UiState::mac_style`] is on.
    pub mac_icons: bool,
    /// The title bar and the ribbon's strip are translucent, so the desktop behind the window
    /// shows through them (blurred where the compositor does that). Read when the window is
    /// created: it needs a transparent surface, so a change shows at the next start.
    pub glass_top: bool,
    /// The opacity of that translucent tint in percent, within
    /// [`theme::GLASS_OPACITY_MIN`]..=100; a value that is not a number reads as the default.
    #[serde(deserialize_with = "lenient_glass_opacity")]
    pub glass_opacity: u8,
}

// A hand-edited number out of range or of the wrong kind must not cost the rest of `ui.json`
// (a field serde cannot read rejects the whole file), so these three read any JSON value.
fn lenient_wheel_speed<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(v.as_f64().and_then(clamp_wheel_speed).unwrap_or(100))
}

fn lenient_wheel_acceleration<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u16, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(v.as_f64().and_then(clamp_wheel_acceleration).unwrap_or(1))
}

fn lenient_glass_opacity<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u8, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    Ok(v.as_f64().and_then(clamp_glass_opacity).unwrap_or(theme::GLASS_OPACITY_DEFAULT))
}

/// The slowest and fastest mouse wheel speeds, in percent.
pub const WHEEL_SPEED_MIN: u16 = 5;
pub const WHEEL_SPEED_MAX: u16 = 400;
/// The strongest mouse wheel acceleration: the fastest turn scrolls this many times as far.
pub const WHEEL_ACCELERATION_MAX: u16 = 20;

/// A requested mouse wheel speed, rounded and clamped to the supported range; `None` when it is
/// not a number.
pub fn clamp_wheel_speed(percent: f64) -> Option<u16> {
    percent.is_finite().then(|| percent.round().clamp(f64::from(WHEEL_SPEED_MIN), f64::from(WHEEL_SPEED_MAX)) as u16)
}

/// A requested mouse wheel acceleration, rounded and clamped to the supported range; `None`
/// when it is not a number.
pub fn clamp_wheel_acceleration(gain: f64) -> Option<u16> {
    gain.is_finite().then(|| gain.round().clamp(1.0, f64::from(WHEEL_ACCELERATION_MAX)) as u16)
}

/// A requested opacity of the translucent title area in percent, rounded and clamped to the
/// supported range; `None` when it is not a number.
pub fn clamp_glass_opacity(percent: f64) -> Option<u8> {
    percent.is_finite().then(|| percent.round().clamp(f64::from(theme::GLASS_OPACITY_MIN), 100.0) as u8)
}

/// How fast the wheel has been turning, for the wheel acceleration preference: a slow turn
/// scrolls at the plain speed, a fast one scrolls further for the same turn.
#[derive(Clone, Debug, Default)]
pub struct WheelPace {
    /// When, and by how many lines, the wheel turned in the last moments.
    turns: std::collections::VecDeque<(f64, f32)>,
}

impl WheelPace {
    /// The stretch of time the pace is measured over, in seconds. One detent in it stays under
    /// [`WheelPace::SLOW`], so a single click never accelerates.
    pub const WINDOW: f64 = 0.2;
    /// Lines a second up to which the wheel scrolls at its plain speed.
    pub const SLOW: f32 = 6.0;
    /// Lines a second from which the acceleration is full.
    pub const FAST: f32 = 30.0;
    /// Turns kept at most (a frame adds one).
    const KEPT: usize = 256;

    /// Records `lines` of wheel travel at time `now` (seconds).
    pub fn turned(&mut self, now: f64, lines: f32) {
        if !(lines.is_finite() && lines > 0.0 && now.is_finite()) {
            return;
        }
        if self.turns.len() >= Self::KEPT {
            self.turns.pop_front();
        }
        self.turns.push_back((now, lines.min(1.0e4)));
    }

    /// The wheel's pace at `now`, in lines a second.
    pub fn lines_per_second(&mut self, now: f64) -> f32 {
        // A clock that went backwards (another window's) starts over.
        while self.turns.front().is_some_and(|(t, _)| !(now - Self::WINDOW..=now).contains(t)) {
            self.turns.pop_front();
        }
        self.turns.iter().map(|(_, lines)| lines).sum::<f32>() / Self::WINDOW as f32
    }

    /// What a scroll is multiplied by at `pace` lines a second when the fastest turn scrolls
    /// `top` times as far: 1 up to [`WheelPace::SLOW`], easing up to `top` at [`WheelPace::FAST`].
    pub fn gain(pace: f32, top: f32) -> f32 {
        if !(pace.is_finite() && top.is_finite()) || top <= 1.0 {
            return 1.0;
        }
        let t = ((pace - Self::SLOW) / (Self::FAST - Self::SLOW)).clamp(0.0, 1.0);
        1.0 + (top - 1.0) * t * t * (3.0 - 2.0 * t)
    }
}

/// The macOS style interface when nothing was saved: off in the desktop app, where it is a
/// preference, and on in the web build. A page embedded with an opaque origin has no storage, so
/// no saved preference ever reaches it: there the default is the only way the style shows.
pub const MAC_STYLE_DEFAULT: bool = cfg!(target_arch = "wasm32");

/// Whether the app runs in a window of its own, with a title bar it may put window buttons in
/// and a surface that can be transparent. Not on the web, where it is a page in a browser tab
/// or in a host's frame.
pub const HOST_WINDOW: bool = cfg!(not(target_arch = "wasm32"));

impl Default for UiState {
    fn default() -> Self {
        UiState {
            brightness: theme::Brightness::Light,
            tab: "Home".into(),
            ribbon_collapsed: false,
            view: ViewMode::Normal,
            notes: true,
            notes_height: 52.0,
            thumbs_width: 236.0,
            thumbs_scroll: 0.0,
            pane: None,
            pane_width: 300.0,
            ruler: false,
            gridlines: false,
            handout_per_page: 6,
            guides: false,
            smart_guides: true,
            zoom: None,
            sorter_zoom: 1.0,
            recent: vec![],
            presenter_view: true,
            show_keep_cursor: false,
            ui_scale: 1.0,
            format_tab: "fill".into(),
            smartart_row: 0,
            smartart_focus: None,
            smartart_drafts: (0, vec![]),
            grayscale: false,
            comment_focus: None,
            qat: qat::defaults(),
            wheel_speed: 100,
            wheel_acceleration: 1,
            mac_style: MAC_STYLE_DEFAULT,
            mac_icons: false,
            glass_top: false,
            glass_opacity: theme::GLASS_OPACITY_DEFAULT,
        }
    }
}

/// The editor's zoom range (1 = 100 %).
pub const ZOOM_RANGE: std::ops::RangeInclusive<f32> = 0.1..=4.0;

impl UiState {
    /// The state with every value usable: `ui.json` is a file on disk, and a damaged or
    /// hand-edited one must not stop the window from opening. A zoom of 10,000 % asked the
    /// renderer for a texture larger than memory at start-up; panel sizes, scales and names are
    /// brought into range the same way, and the recent list is cut to its usual length.
    pub fn sanitized(mut self) -> UiState {
        let d = UiState::default();
        let within = |v: f32, lo: f32, hi: f32, default: f32| if v.is_finite() { v.clamp(lo, hi) } else { default };
        self.zoom = self.zoom.filter(|z| z.is_finite() && *z > 0.0).map(|z| z.clamp(*ZOOM_RANGE.start(), *ZOOM_RANGE.end()));
        self.sorter_zoom = within(self.sorter_zoom, 0.5, 3.0, d.sorter_zoom);
        self.ui_scale = within(self.ui_scale, 0.5, 3.0, d.ui_scale);
        self.notes_height = within(self.notes_height, 0.0, 2000.0, d.notes_height);
        self.thumbs_width = within(self.thumbs_width, 60.0, 1000.0, d.thumbs_width);
        self.pane_width = within(self.pane_width, 240.0, 520.0, d.pane_width);
        let short = |s: &String| s.len() <= 64;
        if !short(&self.tab) {
            self.tab = d.tab;
        }
        if !short(&self.format_tab) {
            self.format_tab = d.format_tab;
        }
        self.pane = self.pane.filter(short);
        self.recent.retain(|p| !p.is_empty() && p.len() <= 4096 && !p.contains('\0'));
        self.recent.dedup();
        self.recent.truncate(RECENT_MAX);
        self.wheel_speed = self.wheel_speed.clamp(WHEEL_SPEED_MIN, WHEEL_SPEED_MAX);
        self.wheel_acceleration = self.wheel_acceleration.clamp(1, WHEEL_ACCELERATION_MAX);
        self.glass_opacity = self.glass_opacity.clamp(theme::GLASS_OPACITY_MIN, 100);
        self
    }

    /// What a stepped wheel event's scroll is multiplied by (see [`UiState::wheel_speed`]).
    pub fn wheel_factor(&self) -> f32 {
        f32::from(self.wheel_speed.clamp(WHEEL_SPEED_MIN, WHEEL_SPEED_MAX)) / 100.0
    }
}

/// How many recent files File › Open and Home list.
pub const RECENT_MAX: usize = 12;

/// The live target/selection stamp used to detect a new application interruption without
/// discarding the retired composition's origin. Owner is optional because an interruption can
/// remove the canvas target entirely.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ImeTerminalStamp {
    pub(crate) owner: Option<egui::Id>,
    pub(crate) revision: u64,
    pub(crate) anchor: Option<(usize, usize)>,
    pub(crate) caret: Option<(usize, usize)>,
}

/// The live canvas target and caret/selection stamp a reset fence is bound to.
///
/// The retired composition's origin is deliberately absent: an app-originated interruption can
/// move the destination, and the replacement request belongs to the current destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ImeDestination {
    pub(crate) owner: egui::Id,
    pub(crate) revision: u64,
    pub(crate) anchor: Option<(usize, usize)>,
    pub(crate) caret: Option<(usize, usize)>,
}

/// The actual custom descriptor identity a reset request is allowed to acknowledge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ImeDescriptorKey {
    owner: egui::Id,
    context_generation: u64,
    purpose: egui::IMEPurpose,
}

impl ImeDescriptorKey {
    /// Construct the exact custom-IME descriptor identity from owner, context generation, and
    /// purpose.
    pub(crate) fn new(owner: egui::Id, context_generation: u64, purpose: egui::IMEPurpose) -> Self {
        Self { owner, context_generation, purpose }
    }
}
