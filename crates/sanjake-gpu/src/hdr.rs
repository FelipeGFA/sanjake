//! HDR10 presentation (`SANJAKE_HDR=1`): queries the host display's HDR luminance
//! via `IDXGIOutput6::GetDesc1` for `XDisplayTryEnableHdrMode` and configures
//! the swap chain color space (`DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020`).
//!
//! Ported from Darner (`host/hdr.rs`, GPL-3.0-or-later).

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::Win32::Graphics::Dxgi::Common::{
    DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020, DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709,
    DXGI_FORMAT, DXGI_FORMAT_R10G10B10A2_UNORM,
};
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_HDR_METADATA_HDR10, DXGI_HDR_METADATA_TYPE_HDR10, DXGI_OUTPUT_DESC1,
    DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT, IDXGIFactory1, IDXGIOutput6, IDXGISwapChain3,
    IDXGISwapChain4,
};
use windows::core::Interface;

static HDR_ACTIVE: AtomicBool = AtomicBool::new(false);

/// Whether HDR10 output was opted in via `SANJAKE_HDR=1`.
pub fn hdr_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        std::env::var_os("SANJAKE_HDR").is_some_and(|v| v == "1")
            || std::env::var_os("DARNER_HDR").is_some_and(|v| v == "1")
    })
}

/// Whether the swap chain is currently presenting in HDR10 (PQ / BT.2020).
pub fn hdr_active() -> bool {
    HDR_ACTIVE.load(Ordering::Relaxed)
}

/// SDR UI paper white brightness in nits on an HDR10 output (`SANJAKE_HDR_PAPER_WHITE`, 80..=500, default 150).
pub fn paper_white() -> f32 {
    static NITS: OnceLock<f32> = OnceLock::new();
    *NITS.get_or_init(|| {
        std::env::var("SANJAKE_HDR_PAPER_WHITE")
            .or_else(|_| std::env::var("DARNER_HDR_PAPER_WHITE"))
            .ok()
            .and_then(|s| s.trim().parse::<f32>().ok())
            .filter(|v| v.is_finite())
            .unwrap_or(150.0)
            .clamp(80.0, 500.0)
    })
}

fn output_name(desc: &DXGI_OUTPUT_DESC1) -> String {
    let end = desc
        .DeviceName
        .iter()
        .position(|c| *c == 0)
        .unwrap_or(desc.DeviceName.len());
    String::from_utf16_lossy(&desc.DeviceName[..end])
}

/// Host output HDR should follow. Adapter 0 is the integrated GPU on a
/// Ryzen desktop, so the first output is often the 400-nit panel and the
/// dedicated card's display is never read.
fn output_desc() -> Option<DXGI_OUTPUT_DESC1> {
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let pq = DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020;
        let mut best: Option<DXGI_OUTPUT_DESC1> = None;
        let mut adapter_index = 0u32;
        while let Ok(adapter) = factory.EnumAdapters1(adapter_index) {
            let mut output_index = 0u32;
            while let Ok(output) = adapter.EnumOutputs(output_index) {
                if let Ok(desc) = output.cast::<IDXGIOutput6>().and_then(|o| o.GetDesc1()) {
                    let hdr = desc.ColorSpace == pq;
                    let replace = match &best {
                        None => true,
                        Some(cur) => {
                            let cur_hdr = cur.ColorSpace == pq;
                            (hdr && !cur_hdr)
                                || (hdr == cur_hdr && desc.MaxLuminance > cur.MaxLuminance)
                        }
                    };
                    if replace {
                        best = Some(desc);
                    }
                }
                output_index += 1;
            }
            adapter_index += 1;
        }
        best
    }
}

/// Host display HDR luminance `[min, max, max_full_frame]` in nits when
/// `SANJAKE_HDR=1` and the Windows display is in HDR mode.
pub fn display_info() -> Option<[f32; 3]> {
    static INFO: OnceLock<Option<[f32; 3]>> = OnceLock::new();
    *INFO.get_or_init(|| {
        if !hdr_enabled() {
            return None;
        }
        let Some(d) = output_desc() else {
            tracing::warn!("HDR: could not query DXGI output; falling back to SDR");
            return None;
        };
        tracing::info!(
            device = %output_name(&d),
            color_space = d.ColorSpace.0,
            min_nits = d.MinLuminance,
            max_nits = d.MaxLuminance,
            max_full_nits = d.MaxFullFrameLuminance,
            "HDR display output queried via DXGI"
        );
        if d.ColorSpace != DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020 {
            tracing::warn!(
                color_space = d.ColorSpace.0,
                "HDR: Windows display is not in HDR mode; falling back to SDR"
            );
            return None;
        }
        let override_max = std::env::var("SANJAKE_HDR_MAX_NITS")
            .or_else(|_| std::env::var("DARNER_HDR_MAX_NITS"))
            .ok()
            .and_then(|v| v.trim().parse::<f32>().ok())
            .map(|n| n.clamp(200.0, 10_000.0));
        let min = if d.MinLuminance > 0.0 && d.MinLuminance.is_finite() {
            d.MinLuminance
        } else {
            0.001
        };
        let mut max = if d.MaxLuminance > 100.0 && d.MaxLuminance.is_finite() {
            d.MaxLuminance
        } else {
            1000.0
        };
        let mut max_full = if d.MaxFullFrameLuminance > 100.0 && d.MaxFullFrameLuminance.is_finite() {
            d.MaxFullFrameLuminance
        } else {
            max
        };
        if let Some(m) = override_max {
            max = m;
            max_full = max_full.min(m);
        }
        Some([min, max, max_full])
    })
}

/// The BT.2020 primaries in the HDR10 metadata's units (ten-thousandths of a unit):
/// red, green, blue and the white point.
const BT2020: [[f32; 2]; 4] = [
    [0.708, 0.292],
    [0.170, 0.797],
    [0.131, 0.046],
    [0.3127, 0.3290],
];

/// The HDR10 metadata for display luminance `[min, max, max_full_frame]` in nits.
fn hdr10_metadata([min, max, max_full]: [f32; 3]) -> DXGI_HDR_METADATA_HDR10 {
    let xy = |[x, y]: [f32; 2]| [(x * 50_000.0).round() as u16, (y * 50_000.0).round() as u16];
    DXGI_HDR_METADATA_HDR10 {
        RedPrimary: xy(BT2020[0]),
        GreenPrimary: xy(BT2020[1]),
        BluePrimary: xy(BT2020[2]),
        WhitePoint: xy(BT2020[3]),
        MaxMasteringLuminance: max.round() as u32,
        MinMasteringLuminance: (min * 10_000.0).round() as u32,
        MaxContentLightLevel: max.round().min(65_535.0) as u16,
        MaxFrameAverageLightLevel: max_full.round().min(65_535.0) as u16,
    }
}

/// Configures the swap chain color space for HDR10 when `SANJAKE_HDR=1` is active
/// and the back buffer is 10-bit (`DXGI_FORMAT_R10G10B10A2_UNORM`). The metadata
/// sent matches the display the output was probed on.
pub(crate) fn apply_swap_chain(swap_chain: &IDXGISwapChain3, format: DXGI_FORMAT) {
    let info = display_info();
    let want_hdr = info.is_some() && format == DXGI_FORMAT_R10G10B10A2_UNORM;
    if let Some(lum) = info.filter(|_| want_hdr) {
        let space = DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020;
        // SAFETY: a live swap chain.
        let support = unsafe { swap_chain.CheckColorSpaceSupport(space).unwrap_or(0) };
        let present = support & DXGI_SWAP_CHAIN_COLOR_SPACE_SUPPORT_FLAG_PRESENT.0 as u32 != 0;
        let ok = present && unsafe { swap_chain.SetColorSpace1(space) }.is_ok();
        if !ok {
            // SAFETY: as above.
            let _ = unsafe { swap_chain.SetColorSpace1(DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709) };
            HDR_ACTIVE.store(false, Ordering::Relaxed);
            tracing::warn!(support, "swap chain: cannot show HDR10 (PQ over BT.2020); presenting SDR");
            return;
        }
        let metadata = hdr10_metadata(lum);
        // SAFETY: plain structure bytes.
        let bytes = unsafe {
            std::slice::from_raw_parts(
                std::ptr::from_ref(&metadata).cast::<u8>(),
                size_of::<DXGI_HDR_METADATA_HDR10>(),
            )
        };
        // SAFETY: a live swap chain; the metadata lives until the call returns.
        let told = swap_chain
            .cast::<IDXGISwapChain4>()
            .and_then(|c| unsafe { c.SetHDRMetaData(DXGI_HDR_METADATA_TYPE_HDR10, Some(bytes)) });
        HDR_ACTIVE.store(true, Ordering::Relaxed);
        tracing::info!(
            support,
            max = metadata.MaxMasteringLuminance,
            min_ten_thousandths = metadata.MinMasteringLuminance,
            max_frame_average = metadata.MaxFrameAverageLightLevel,
            metadata = ?told.as_ref().map_err(|e| e.message()),
            "swap chain: HDR10 (DXGI_COLOR_SPACE_RGB_FULL_G2084_NONE_P2020) active"
        );
        return;
    }
    // SAFETY: a live swap chain.
    let _ = unsafe { swap_chain.SetColorSpace1(DXGI_COLOR_SPACE_RGB_FULL_G22_NONE_P709) };
    HDR_ACTIVE.store(false, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_names_the_bt2020_primaries_and_the_display_luminance() {
        let m = hdr10_metadata([0.001, 2015.0, 603.0]);
        assert_eq!(m.RedPrimary, [35_400, 14_600]);
        assert_eq!(m.GreenPrimary, [8500, 39_850]);
        assert_eq!(m.BluePrimary, [6550, 2300]);
        assert_eq!(m.WhitePoint, [15_635, 16_450]);
        assert_eq!(m.MaxMasteringLuminance, 2015);
        assert_eq!(m.MinMasteringLuminance, 10);
        assert_eq!(m.MaxContentLightLevel, 2015);
        assert_eq!(m.MaxFrameAverageLightLevel, 603);
    }
}
