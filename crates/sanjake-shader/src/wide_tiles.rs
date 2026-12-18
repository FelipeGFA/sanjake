//! The tile-list coordinate word: the console's 8-bit X and Y in a dword, widened
//! to 9 bits of X (`(y << 9) | x | flags`) on the programs that write the lists
//! and the programs that read them (`emit::by_hash::WIDE_TILES`, `SANJAKE_WIDE_TILES`).
//! Writers and readers must agree on the format: the rule table is keyed by the
//! code of both sides.
//!
//! Off by default: this game's shadow and tiled programs in `bin/shader-replace`
//! are prebuilt DXIL (`CS_WriteRasterClassificationResults`,
//! `CS_ShadowRenderTiledCascades`, `CS_RTShadowTrace*_Tiled`, ...), which bypass the
//! translated-code patch and keep the console's 8-bit word. Enabling this makes the
//! translated writers/readers disagree with them, corrupting shadow tile coordinates
//! (sun shadows flickering by tile, whole scenes unlit). It is only useful for wide
//! images (> 255 tiles a row) with those replacements off.

use std::cell::Cell;

pub const SWITCH: &str = "SANJAKE_WIDE_TILES";

pub const ON_BY_DEFAULT: bool = false;

thread_local! {
    static WITHOUT: Cell<bool> = const { Cell::new(false) };
}

pub fn enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    !WITHOUT.get() && *ENABLED.get_or_init(|| chosen(std::env::var(SWITCH).ok().as_deref()))
}

/// A `SANJAKE_WIDE_TILES` value: `0` off, `1` on, anything else or none the default.
fn chosen(value: Option<&str>) -> bool {
    match value.map(str::trim) {
        Some("0") => false,
        Some("1") => true,
        _ => ON_BY_DEFAULT,
    }
}

/// Runs `f` with the widened word off on this thread, for the tests and the check tool.
pub fn without<T>(f: impl FnOnce() -> T) -> T {
    let was = WITHOUT.replace(true);
    let r = f();
    WITHOUT.set(was);
    r
}

/// The console's word: X in bits 0..8, Y in 8..16, flags above.
pub fn old_word(x: u32, y: u32, flags: u32) -> u32 {
    (y << 8) | x | (flags << 16)
}

/// The fields of the console's word.
pub fn old_fields(word: u32) -> (u32, u32, u32) {
    (word & 0xFF, (word >> 8) & 0xFF, word >> 16)
}

/// The widened word: 9 bits of X (0..512), 8 bits of Y, flags above bit 16;
/// bit 15 stays set so the high flags are unchanged.
pub fn word(x: u32, y: u32, flags: u32) -> u32 {
    x | (y << 9) | ((flags << 16) & 0xFFFE_0000)
}

/// The fields of the widened word.
pub fn fields(word: u32) -> (u32, u32, u32) {
    (word & 0x1FF, (word >> 9) & 0xFF, (word >> 16) | 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_setting_reads_zero_as_the_titles_word() {
        assert!(!ON_BY_DEFAULT, "prebuilt shadow/tiled replacements keep the console's 8-bit word");
        assert_eq!(chosen(None), ON_BY_DEFAULT);
        assert_eq!(chosen(Some("")), ON_BY_DEFAULT);
        assert!(!chosen(Some("0")) && !chosen(Some(" 0 ")));
        assert!(chosen(Some("1")));
    }

    #[test]
    fn without_holds_on_this_thread_while_it_runs() {
        let before = enabled();
        assert!(!without(enabled));
        assert_eq!(enabled(), before);
        assert!(without(|| without(|| !enabled()) && !enabled()));
        assert_eq!(enabled(), before);
    }

    #[test]
    fn the_widened_word_decodes_as_the_titles_below_256_and_whole_up_to_511() {
        let flags = [
            0x0001, 0x0003, 0x2005, 0x4001, 0x8001, 0xFFFF, 0x7FFF, 0x0A41,
        ];
        for y in 0..256 {
            for x in 0..512 {
                for &f in &flags {
                    assert_eq!(fields(word(x, y, f)), (x, y, f), "({x}, {y}, {f:#x})");
                    if x < 256 {
                        assert_eq!(fields(word(x, y, f)), old_fields(old_word(x, y, f)));
                    }
                }
            }
        }
        assert_eq!(old_fields(old_word(256 + 7, 4, 1)), (7, 5, 1));
    }
}
