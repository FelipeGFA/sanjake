use super::super::{Band, Panel, Tone, panels};
use super::canvas::{Align, Canvas, Face};
use super::paint::{S_ACCENT, S_LABEL, S_SURFACE, S_TEXT, card};

fn height(band: &Band) -> u32 {
    match band {
        Band::Title => 26,
        Band::Head => 38,
        Band::Bars(_) => 36,
        Band::Meter { thick, .. } => u32::from(*thick) + 4,
        _ => 18,
    }
}

fn colour(t: Tone) -> [u8; 3] {
    match t {
        Tone::Dim => S_LABEL,
        Tone::Fixed => [255, 189, 92],
        Tone::Heading => S_ACCENT,
        Tone::Rgb(c) => c,
        _ => S_TEXT,
    }
}

pub(super) fn paint(panel: &Panel, (w, h): (u32, u32), width: u32) -> Canvas {
    let total = panel.rows.iter().map(|r| height(&r.band)).sum::<u32>() + 20;
    let k = (super::small::scale(h) * panels::scale())
        .min(h as f32 * 0.95 / total as f32)
        .min(w as f32 * 0.94 / width as f32);
    let px = |v: u32| (v as f32 * k).round() as u32;
    let mut c = Canvas::new(px(width).max(1), px(total).max(1));
    c.k = k;
    c.face = Face::Ui;
    card(&mut c);
    let mut y = 10;
    for row in &panel.rows {
        let bottom = y + height(&row.band);
        let mut rect = |x: u32, top: u32, end: u32, bottom: u32, colour, radius| {
            c.rounded(
                (
                    x as f32,
                    top as f32,
                    end.saturating_sub(x) as f32,
                    bottom.saturating_sub(top) as f32,
                ),
                radius * k,
                colour,
                1.0,
            );
        };
        let (l, r) = (px(12), px(width - 12));
        match &row.band {
            Band::Title => {
                rect(l, px(y), r, px(bottom - 2), S_SURFACE, 6.0);
                rect(l, px(y + 6), l + px(3), px(bottom - 8), S_ACCENT, 1.5);
            }
            Band::Bars(bars) => {
                rect(l, px(y), r, px(bottom - 4), S_SURFACE, 5.0);
                let count = bars.len().max(1) as u32;
                for (i, &(v, t)) in bars.iter().enumerate() {
                    let x = l + (r - l) * i as u32 / count;
                    let end = l + (r - l) * (i as u32 + 1) / count;
                    let top = px(bottom - 4) - (px(30) * u32::from(v) / 255).max(1).min(px(30));
                    rect(
                        x,
                        top,
                        end.saturating_sub(u32::from(end > x + 2)),
                        px(bottom - 4),
                        if t == Tone::Fixed {
                            [255, 106, 118]
                        } else {
                            S_ACCENT
                        },
                        0.8,
                    );
                }
            }
            Band::Meter { parts, mark, .. } => {
                rect(l, px(y), r, px(bottom - 4), [42, 44, 57], 3.0);
                let at = |n: u16| l + (r - l) * u32::from(n) / 65535;
                let mut used = 0u16;
                for &(share, rgb) in parts {
                    let end = used.saturating_add(share);
                    rect(at(used), px(y), at(end), px(bottom - 4), rgb, 2.0);
                    used = end;
                }
                if let Some(m) = mark {
                    let x = at(*m).min(r.saturating_sub(1));
                    rect(x, px(y), (x + 1).min(r), px(bottom - 3), S_TEXT, 0.0);
                }
            }
            _ => {}
        }
        let mut left = if row.band == Band::Title {
            21.0 * k
        } else {
            12.0 * k
        };
        for (i, s) in row.spans.iter().enumerate() {
            let head = row.band == Band::Head;
            let title = row.band == Band::Title;
            let right = i > 0 && i + 1 == row.spans.len();
            let brand = title && y == 10 && i == 0 && s.text == "SANJAKE";
            c.face = if brand { Face::Brand } else { Face::Ui };
            let (size, weight) = if brand {
                (16.0, 590)
            } else if head && i == 0 {
                (28.0, 590)
            } else if head {
                (14.0, 590)
            } else if title || right {
                (12.0, 590)
            } else {
                (12.0, 400)
            };
            let top = (y as f32 + (height(&row.band) as f32 - size * 1.25) * 0.5) * k;
            left += c.text(
                if right {
                    r as f32 - if title { 7.0 * k } else { 0.0 }
                } else {
                    left
                },
                top,
                size * k,
                weight,
                if brand { S_TEXT } else { colour(s.tone) },
                1.0,
                if right { Align::Right } else { Align::Left },
                &s.text,
            ) + 6.0 * k;
        }
        y = bottom;
    }
    c
}

#[test]
fn full_panel_fits_with_all_memory_rows() {
    use super::super::Row;
    let panel = Panel {
        columns: 44,
        rows: (0..64)
            .map(|_| Row {
                band: Band::Plain,
                spans: vec![],
            })
            .collect(),
    };
    for (w, h) in [(1280, 720), (1920, 1080), (3840, 2160)] {
        let c = paint(&panel, (w, h), 324);
        assert!(c.h < h && c.w < w && c.w > 0);
        assert_eq!(c.px[3], 0);
        assert!(c.px[((c.h / 2 * c.w + c.w / 2) * 4 + 3) as usize] > 0);
    }
}
