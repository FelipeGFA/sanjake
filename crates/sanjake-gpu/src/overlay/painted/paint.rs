// Ported from the author's own panels for VIctory and Darner (their `hud.rs`): the palette.
//! What a painted panel is drawn from: the figures of the moment ([`Snapshot`]) and the palette.

/// The figures a painted panel is drawn from, taken every half second.
#[derive(Clone)]
pub(super) struct Snapshot {
    /// The title's frame rate, its frame time and the 1 % low's rate.
    pub(super) fps: f64,
    pub(super) frame_ms: f64,
    pub(super) low1_fps: f64,
    /// Frame generation: frames shown for each of the title's (0: off), and whether it is AMD's.
    pub(super) generation: (u32, bool),
    /// The frames a second the screen shows (generated ones included).
    pub(super) screen_fps: f64,
    /// Whether any frame counts yet (until then the figures show "--").
    pub(super) counted: bool,
    /// How busy the card was in the last second (percent), once known; the card's own memory in
    /// use and its budget (GB), where the host says; the game's memory in the PC's (GB).
    pub(super) busy: Option<f32>,
    pub(super) vram: Option<(f64, f64)>,
    pub(super) ram: f64,
}

// The small performance panel's palette, the launcher's: its text, its labels, its accent, its ground.
pub(super) const S_TEXT: [u8; 3] = [245, 242, 237];
pub(super) const S_LABEL: [u8; 3] = [168, 166, 178];
pub(super) const S_ACCENT: [u8; 3] = [255, 121, 72];
pub(super) const S_GROUND: [u8; 3] = [21, 22, 29];
pub(super) const S_SURFACE: [u8; 3] = [32, 34, 45];
pub(super) const S_LINE: [u8; 3] = [73, 71, 85];
pub(super) const S_OK: [u8; 3] = [95, 224, 161];

pub(super) fn card(c: &mut super::canvas::Canvas) {
    let (w, h, k) = (c.w as f32, c.h as f32, c.k);
    let edge = k.max(1.0);
    let r = 12.0 * k;
    let panels = super::super::panels::background();
    let bg = if panels == super::super::panels::COLOURS[0].1 {
        S_GROUND
    } else {
        panels[3].map(|channel| (channel * 0.45) as u8)
    };
    c.rounded((0.0, 0.0, w, h), r, S_LINE, 0.52);
    c.rounded(
        (edge, edge, w - 2.0 * edge, h - 2.0 * edge),
        (r - edge).max(0.0),
        bg,
        super::super::panels::opacity(),
    );
}

// Palette (sRGB 0..255), the settings menu's.
pub(super) const O_WHITE: [u8; 3] = [255, 255, 255];
pub(super) const O_LABEL: [u8; 3] = [213, 162, 212];
pub(super) const O_CYAN: [u8; 3] = [253, 116, 175];
