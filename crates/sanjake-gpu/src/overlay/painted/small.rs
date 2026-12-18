//! The small performance panel: one line in the style of the others, the frame rate (and with frame
//! generation the rate shown), then unless hidden the frame time and the 1 % low, then how busy the
//! card is, its memory and the game's.

use super::super::panels::{self, Part};
use super::canvas::{Align, Canvas};
use super::paint::{S_ACCENT, S_LABEL, S_TEXT, Snapshot};

/// The reference's height: layouts are drawn for a screen of this many pixels and scaled to the
/// screen's own.
const REF_H: f32 = 941.0;

/// Reference units to pixels for a screen `height` high.
pub(super) fn scale(height: u32) -> f32 {
    (height as f32 / REF_H).max(0.5)
}

/// Compact two-line card. Optional counters leave the card's width stable while it is visible.
pub(in crate::overlay) const HEIGHT: f32 = 46.0;

pub(super) fn paint(s: &Snapshot, height: u32) -> Canvas {
    let k = scale(height) * panels::scale();
    let detail = panels::shows(Part::SmallDetail);
    let width = if detail { 296.0 } else { 246.0 };
    let mut c = Canvas::new((width * k).ceil() as u32, (HEIGHT * k).ceil() as u32);
    c.k = k;
    super::paint::card(&mut c);

    let write = |c: &mut Canvas, x: f32, y: f32, size: f32, color, align, text: &str| {
        c.text(x * k, y * k, size * k, 590, color, 1.0, align, text) / k
    };
    c.face = super::canvas::Face::Ui;
    let rate = format!("{:.0}", s.fps);
    let rate_w = write(&mut c, 12.0, 4.0, 21.0, S_TEXT, Align::Left, &rate);
    let unit_x = 13.0 + rate_w;
    let unit_w = write(&mut c, unit_x, 13.0, 11.0, S_ACCENT, Align::Left, "FPS");
    if s.generation.0 > 1 {
        let x = unit_x + unit_w + 4.0;
        c.rounded(
            (x * k, 10.0 * k, 58.0 * k, 16.0 * k),
            5.0 * k,
            super::paint::S_OK,
            0.17,
        );
        write(
            &mut c,
            x + 4.0,
            10.0,
            11.0,
            super::paint::S_OK,
            Align::Left,
            &format!("FG ~{:.0}", s.screen_fps),
        );
    }
    if detail {
        let low = if s.counted {
            format!("{:.0}", s.low1_fps)
        } else {
            "—".into()
        };
        write(
            &mut c,
            width - 10.0,
            11.0,
            11.0,
            S_TEXT,
            Align::Right,
            &format!("{:.1} ms   ·   1% {low}", s.frame_ms),
        );
    }
    let gpu = s.busy.map_or("—".into(), |v| format!("{v:.0}%"));
    let vram = s.vram.map_or("—".into(), |(used, budget)| {
        format!("{used:.1}/{budget:.1} GB")
    });
    write(
        &mut c,
        12.0,
        29.0,
        11.0,
        S_LABEL,
        Align::Left,
        &format!("GPU {gpu}    VRAM {vram}    RAM {:.1} GB", s.ram),
    );
    c
}
