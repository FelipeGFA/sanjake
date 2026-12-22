//! Perfis gráficos e recomendação para este PC, como mudanças em `options.ini`/`settings.ini`.

use crate::hw::Hardware;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangeSet {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub console: Option<String>,
    pub options: BTreeMap<String, String>,
    pub settings: BTreeMap<String, String>,
    pub prefs: BTreeMap<String, String>,
}

impl ChangeSet {
    fn opt(&mut self, k: &str, v: &str) {
        self.options.insert(k.into(), v.into());
    }
    fn set(&mut self, k: &str, v: &str) {
        self.settings.insert(k.into(), v.into());
    }
    fn pref(&mut self, k: &str, v: &str) {
        self.prefs.insert(k.into(), v.into());
    }
}

fn provider(hw: &Hardware) -> &'static str {
    if hw.has_nvidia && hw.gpu.to_ascii_uppercase().contains("RTX") {
        "dlss"
    } else {
        "fsr"
    }
}

fn rtx_series(gpu: &str) -> Option<u32> {
    let g = gpu.to_ascii_uppercase();
    g.split("RTX").skip(1).find_map(|rest| {
        let digits: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
        (digits.len() == 4).then(|| digits[..1].parse().ok()).flatten()
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    Low,
    Entry,
    Mid,
    High,
}

pub fn gpu_tier(gpu: &str) -> Tier {
    let g = gpu.to_ascii_uppercase();
    let number = |after: &str| -> Option<u32> {
        g.split(after).skip(1).find_map(|rest| {
            let digits: String = rest.trim_start().chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse().ok()
        })
    };
    let ti = g.contains(" TI") || g.contains("-TI");
    let xt = g.contains(" XT") || g.contains(" XTX");
    let tier = if let Some(n) = number("RTX") {
        match (n / 1000, n % 1000) {
            (2, m) if m < 70 => Tier::Entry,
            (2, _) => Tier::Mid,
            (3, m) if m <= 50 => Tier::Entry,
            (3, 60) if !ti => Tier::Entry,
            (3, m) if m < 80 => Tier::Mid,
            (4 | 5, m) if m <= 50 => Tier::Entry,
            (4, 60) if !ti => Tier::Entry,
            (4 | 5, m) if m < 70 => Tier::Mid,
            (2..=9, _) => Tier::High,
            _ => Tier::Mid,
        }
    } else if g.contains("GTX") {
        Tier::Low
    } else if let Some(n) = number("RX") {
        match n {
            ..=6500 => Tier::Low,
            6600..=6699 => Tier::Entry,
            6700..=6799 => Tier::Mid,
            6800 if !xt => Tier::Mid,
            6800..=6999 => Tier::High,
            7600..=7699 => Tier::Entry,
            7700..=7799 => Tier::Mid,
            7800..=7999 => Tier::High,
            9060..=9069 => Tier::Mid,
            9070..=9099 => Tier::High,
            _ => Tier::Mid,
        }
    } else if g.contains("ARC") {
        Tier::Entry
    } else if g.contains("INTEL") || (g.contains("RADEON") && (g.contains("GRAPHICS") || g.contains("780M") || g.contains("890M"))) {
        Tier::Low
    } else {
        Tier::Mid
    };
    if g.contains("LAPTOP") || g.contains("MOBILE") || g.contains(" MAX-Q") {
        match tier {
            Tier::High => Tier::Mid,
            Tier::Mid => Tier::Entry,
            _ => Tier::Low,
        }
    } else {
        tier
    }
}

fn population_for(hw: &Hardware) -> Option<&'static str> {
    let by_threads = match hw.threads {
        0 => return None,
        1..=4 => "50",
        5..=8 => "75",
        _ => "100",
    };
    let name = hw.cpu.to_ascii_uppercase();
    let old_server = name.contains("XEON") && name.contains("E5-");
    Some(if old_server && by_threads == "100" { "75" } else { by_threads })
}

fn wants_sharper_textures(hw: &Hardware) -> bool {
    hw.vram_gb >= 11.5
}

fn holds_few_pipelines(hw: &Hardware) -> bool {
    hw.vram_gb > 0.0 && hw.vram_gb < 10.0
}

/// Lê o perfil PS5 Pro de `bin/sanjake-ps5-pro.psd1`.
pub fn load_ps5_pro(root: &Path) -> Vec<(String, String)> {
    let text = crate::ini::read_text_or_empty(&root.join("bin").join("sanjake-ps5-pro.psd1"));
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with('@') {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else { continue };
        let key = k.trim().to_ascii_lowercase();
        let value = v.trim().trim_end_matches(',').trim().trim_matches('\'').to_string();
        if !key.is_empty() && !value.is_empty() {
            out.push((key, value));
        }
    }
    out
}

fn ps5_pro_fallback() -> Vec<(String, String)> {
    const PAIRS: &[(&str, &str)] = &[
        ("motion_blur", "off"),
        ("bvh_quality", "ultra"),
        ("rt_directional_shadows", "low"),
        ("rt_lod_light_shadows", "on"),
        ("rt_dynamic_shadows", "on"),
        ("global_illumination_quality", "high"),
        ("reflection_quality", "high"),
        ("mirror_quality", "high"),
        ("directional_shadow_quality", "medium"),
        ("local_shadow_quality", "low"),
        ("shadow_soft_shadows", "low"),
        ("directional_screen_space_shadow_quality", "2"),
        ("desired_fps", "60"),
        ("graphics_quality_preset", "3"),
        ("lighting_quality", "high"),
        ("particle_quality", "high"),
        ("subsurface_scatter_quality", "high"),
        ("tessellation", "high"),
        ("texture_quality", "high"),
        ("volumetrics_quality", "medium"),
        ("water_quality", "high"),
        ("async_compute_enabled", "on"),
        ("damage_models_enabled", "on"),
        ("decal_quality", "high"),
        ("decoration_texture_shift", "0"),
        ("deepsurface_quality", "high"),
        ("fur_display_quality", "high"),
        ("hair_gpu_memory_budget", "high"),
        ("hair_simulation_quality", "high"),
        ("texture_streaming_quality", "medium"),
        ("people_texture_limit", "high"),
        ("people_props_texture_limit", "high"),
        ("pom_quality", "high"),
        ("shadow_alpha_shadow_quality", "high"),
        ("shadow_alpha_tinted_shadows", "on"),
        ("shadow_grass_shadows", "high"),
        ("shadow_long_shadows", "on"),
        ("shadow_particle_shadows", "on"),
        ("tree_tessellation_enabled", "on"),
        ("vehicle_texture_limit", "ultra"),
        ("vehicle_hd_count", "2"),
        ("volumetrics_lighting_quality", "medium"),
        ("volumetrics_raymarch_resolution_unclamped", "on"),
        ("water_lighting_quality", "high"),
        ("water_simulation_quality", "high"),
        ("water_surface_wave_sim_quality", "high"),
        ("weapon_texture_limit", "medium"),
        ("map_msaa", "on"),
        ("vrs_enabled", "on"),
        ("timecycle_quality", "medium"),
    ];
    PAIRS.iter().map(|(k, v)| ((*k).to_string(), (*v).to_string())).collect()
}

fn reset_ps5_pro_overrides(cs: &mut ChangeSet) {
    for (key, _) in ps5_pro_fallback() {
        cs.set(&key, "default");
    }
}

// On 8 GiB cards let streaming pressure reduce distant detail only when needed.
fn texture_detail(vram: f64) -> &'static str {
    if vram > 0.0 && vram < 7.0 {
        "2 levels down"
    } else if vram > 0.0 && vram < 7.5 {
        "1 level down"
    } else {
        "full"
    }
}

pub fn profile_changes(hw: &Hardware, name: &str, root: &Path) -> Result<ChangeSet, String> {
    let mut cs = ChangeSet::default();
    // PS5 Pro overrides stay in settings.ini after another profile is chosen unless cleared here.
    reset_ps5_pro_overrides(&mut cs);
    let by = provider(hw);
    if hw.vram_gb >= 7.5 {
        cs.set("texture_distance_all", "1");
    }
    match name {
        "Desempenho" => {
            cs.console = Some("s".into());
            cs.set("upscaler", by);
            cs.set("upscaler_mode", "performance");
            cs.set("texture_detail", if hw.vram_gb >= 7.5 { "full" } else { "1 level down" });
            cs.set("motion_blur", "off");
            cs.set("depth_of_field", "0");
        }
        "Equilíbrio" => {
            cs.console = Some("s".into());
            cs.set("upscaler", by);
            cs.set("upscaler_mode", "quality");
            cs.set("texture_detail", "full");
            cs.set("motion_blur", "default");
            cs.set("depth_of_field", "default");
        }
        "Qualidade" => {
            cs.console = Some("x".into());
            cs.set("upscaler", by);
            cs.set("upscaler_mode", "native");
            cs.set("texture_detail", "full");
            cs.set("motion_blur", "default");
            cs.set("depth_of_field", "default");
        }
        "Leve" | "Balanceado" | "Alto" | "PS5 Pro" => {
            let v = hw.vram_gb;
            let known = v > 0.0;
            let (mode, rate, texture, console, ultra_off, render, grass, textures, people) = match name {
                "Leve" => ("performance", "30", if known { texture_detail(v) } else { "1 level down" }, "s", true, "0.75", "0.5", if v >= 7.5 { "1" } else { "0.75" }, "50"),
                "Balanceado" => (
                    "quality",
                    "60",
                    texture_detail(v),
                    if known && v < 9.0 { "s" } else { "x" },
                    true,
                    "1",
                    "1",
                    "1",
                    "100",
                ),
                "Alto" => (
                    if hw.screen_h > 0 && hw.screen_h <= 1080 { "native" } else { "quality" },
                    "60",
                    if known && v < 7.5 { "1 level down" } else { "full" },
                    "x",
                    false,
                    "1.5",
                    "1",
                    "1",
                    "100",
                ),
                _ => ("quality", "60", if known && v < 7.5 { "1 level down" } else { "full" }, "x", false, "1", "1", "1", "100"),
            };
            cs.console = Some(console.into());
            cs.set("upscaler", by);
            cs.set("upscaler_mode", mode);
            cs.set("frame_rate", rate);
            cs.opt("frame_rate", "default");
            cs.set("texture_detail", texture);
            cs.set("frame_generation", "off");
            cs.opt("xess_fg", "off");
            cs.set("frame_generator", by);
            cs.set("object_detail_distance", render);
            cs.set("grass_lod", grass);
            cs.set("texture_distance_all", textures);
            cs.opt("crowd_density", people);
            cs.opt("traffic_density", people);
            if ultra_off {
                cs.pref("quality_ultra", "off");
            }
            if name == "Alto" && wants_sharper_textures(hw) {
                cs.opt("anisotropy", "16");
                if hw.has_amd {
                    cs.opt("amd_texture_distance", "on");
                    cs.set("texture_distance_all", "1.5");
                }
            }
            if name == "PS5 Pro" {
                cs.pref("quality_ultra", "off");
                let mut ps5 = load_ps5_pro(root);
                if ps5.is_empty() {
                    ps5 = ps5_pro_fallback();
                }
                for (k, v) in ps5 {
                    cs.set(&k, &v);
                }
            }
        }
        "Para este PC" => return Ok(recommendation_changes(hw)),
        other => return Err(format!("Perfil desconhecido: {other}")),
    }
    Ok(cs)
}

pub fn recommendation_changes(hw: &Hardware) -> ChangeSet {
    let mut cs = ChangeSet::default();
    if hw.gpu.is_empty() && hw.screen_w == 0 {
        return cs;
    }
    reset_ps5_pro_overrides(&mut cs);
    const RES_SIZES: [&str; 12] = [
        "3840x2160", "2560x1440", "1920x1080", "1664x936", "1600x900", "1280x720", "5120x2160", "3840x1600", "3440x1440",
        "2560x1080", "5120x1440", "3840x1080",
    ];
    let screen = format!("{}x{}", hw.screen_w, hw.screen_h);
    let fits_output = |w: u32, h: u32| (1280..=7680).contains(&w) && (720..=4320).contains(&h) && w % 2 == 0 && h % 2 == 0;
    let res = if RES_SIZES.contains(&screen.as_str()) {
        screen
    } else if fits_output(hw.screen_w, hw.screen_h) {
        screen
    } else {
        let aspect = f64::from(hw.screen_w) / f64::from(hw.screen_h.max(1));
        let sizes: Vec<(&str, u32, u32)> = RES_SIZES
            .iter()
            .map(|s| {
                let (w, h) = s.split_once('x').unwrap_or(("0", "0"));
                (*s, w.parse().unwrap_or(0), h.parse().unwrap_or(0))
            })
            .collect();
        let fit: Vec<_> = sizes.iter().filter(|s| s.1 <= hw.screen_w && s.2 <= hw.screen_h).collect();
        let largest = |want: f64| {
            fit.iter()
                .filter(|s| (f64::from(s.1) / f64::from(s.2) - want).abs() < 0.05)
                .max_by_key(|s| u64::from(s.1) * u64::from(s.2))
                .map(|s| s.0.to_owned())
        };
        largest(aspect).or_else(|| largest(16.0 / 9.0)).unwrap_or_else(|| "1280x720".into())
    };
    let h: u32 = res.split_once('x').and_then(|(_, h)| h.parse().ok()).unwrap_or(hw.screen_h.max(720));
    let v = hw.vram_gb;
    let tier = gpu_tier(&hw.gpu);
    let mut upscaler = match (h, tier) {
        (..=720, Tier::Low) => "fsr quality",
        (..=720, _) => "fsr ultra quality",
        (..=1080, Tier::Low) => "fsr performance",
        (..=1080, Tier::Entry) => "fsr balanced",
        (..=1080, Tier::Mid) => "fsr quality",
        (..=1080, Tier::High) => "fsr ultra quality",
        (..=1440, Tier::Low | Tier::Entry) => "fsr performance",
        (..=1440, Tier::Mid) => "fsr balanced",
        (..=1440, Tier::High) => "fsr quality",
        (_, Tier::Low | Tier::Entry) => "fsr ultra performance",
        (_, Tier::Mid) => "fsr performance",
        (_, Tier::High) => "fsr balanced",
    }
    .to_string();
    if v > 0.0 && v < 7.0 && upscaler == "fsr quality" {
        upscaler = "fsr balanced".into();
    }
    let upscaler_is_dlss = hw.has_nvidia && hw.gpu.to_ascii_uppercase().contains("RTX");
    if upscaler_is_dlss {
        upscaler = upscaler.replacen("fsr ", "dlss ", 1);
    }
    let (by, mode) = upscaler.split_once(' ').unwrap_or(("fsr", "quality"));
    let mode_setting = if mode == "ultra quality" { "quality" } else { mode };
    cs.set("resolution", &res);
    cs.set("upscaler", by);
    cs.set("upscaler_mode", mode_setting);
    cs.opt("upscaler_scale", if mode == "ultra quality" { "0.77" } else { "default" });
    let rate = if tier == Tier::High && hw.hz >= 59 { "60" } else { "30" };
    cs.set("frame_rate", rate);
    cs.opt("frame_rate", "default");
    let small = v > 0.0 && v < 9.0;
    cs.set("texture_detail", texture_detail(v));
    cs.console = Some(if small { "s" } else { "x" }.into());
    cs.opt("card_budget", "default");
    cs.opt("stream_budget", "default");
    let upgrades = if v >= 11.5 && tier == Tier::High { "20" } else { "default" };
    cs.set("texture_upgrades_a_frame", upgrades);
    if small {
        cs.set("frame_generation", "off");
        cs.opt("xess_fg", "off");
        cs.set("frame_generator", by);
    }
    cs.set("upscaler_sharpening", "0.5");
    if wants_sharper_textures(hw) {
        cs.opt("anisotropy", "16");
        if hw.has_amd {
            cs.opt("amd_texture_distance", "on");
        }
    }
    if holds_few_pipelines(hw) {
        cs.opt("pipelines_all", "off");
        cs.opt("pipeline_hold", "drawn");
    }
    if upscaler_is_dlss {
        let older = matches!(rtx_series(&hw.gpu), Some(2 | 3));
        cs.opt("dlss_version", if older { "3.7.20" } else { "newest" });
    }
    if let Some(part) = population_for(hw) {
        cs.opt("crowd_density", part);
        cs.opt("traffic_density", part);
    }
    if (v > 0.0 && v < 7.0) || tier <= Tier::Entry {
        cs.set("object_detail_distance", "0.75");
        cs.set("grass_lod", "0.5");
        cs.set("texture_distance_all", "0.75");
    }
    if v >= 7.5 {
        cs.set("texture_distance_all", "1");
    }
    cs.set("motion_blur", "off");
    cs
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hw(gpu: &str, vram: f64, w: u32, h: u32, hz: u32) -> Hardware {
        Hardware {
            gpu: gpu.into(),
            cpu: "AMD Ryzen 5 5600 6-Core Processor".into(),
            threads: 12,
            vram_gb: vram,
            ram_gb: 16.0,
            commit_gb: 24.0,
            screen_w: w,
            screen_h: h,
            hz,
            has_nvidia: gpu.to_ascii_uppercase().contains("RTX") || gpu.to_ascii_uppercase().contains("NVIDIA"),
            has_amd: gpu.contains("AMD") || gpu.contains("Radeon"),
            has_rtx: gpu.to_ascii_uppercase().contains("RTX"),
            ..Default::default()
        }
    }

    #[test]
    fn profiles_set_the_expected_choices() {
        let rx = hw("AMD Radeon RX 6650 XT", 8.0, 1920, 1080, 60);
        for name in ["Desempenho", "Equilíbrio", "Qualidade", "Leve", "Balanceado", "Alto"] {
            let changes = profile_changes(&rx, name, std::path::Path::new(".")).unwrap();
            assert_eq!(changes.settings["texture_detail"], "full", "{name}");
            assert_eq!(changes.settings["texture_distance_all"], "1", "{name}");
        }
        assert_eq!(texture_detail(6.0), "2 levels down");
        assert_eq!(texture_detail(7.0), "1 level down");
        assert_eq!(texture_detail(7.96), "full");
        let light = profile_changes(&rx, "Leve", std::path::Path::new(".")).unwrap();
        assert_eq!(light.settings["upscaler_mode"], "performance");
        assert_eq!(light.console.as_deref(), Some("s"));
        assert_eq!(light.options["crowd_density"], "50");
        let high = profile_changes(&rx, "Alto", std::path::Path::new(".")).unwrap();
        assert_eq!(high.settings["upscaler_mode"], "native");
        assert_eq!(high.console.as_deref(), Some("x"));
        let legacy = profile_changes(&rx, "Qualidade", std::path::Path::new(".")).unwrap();
        assert_eq!(legacy.settings["upscaler_mode"], "native");
        assert_eq!(legacy.settings["global_illumination_quality"], "default");
        assert_eq!(legacy.settings["bvh_quality"], "default");
        assert!(profile_changes(&rx, "Nope", std::path::Path::new(".")).is_err());
    }

    #[test]
    fn recommendation_for_8gb_radeon_is_series_s_and_1080p() {
        let rx = hw("AMD Radeon RX 6650 XT", 8.0, 1920, 1080, 60);
        let r = recommendation_changes(&rx);
        assert_eq!(r.settings["resolution"], "1920x1080");
        assert_eq!(r.settings["texture_detail"], "full");
        assert_eq!(r.settings["texture_distance_all"], "1");
        assert_eq!(r.console.as_deref(), Some("s"));
        assert_eq!(r.options["crowd_density"], "100");
        assert_eq!(r.settings["frame_rate"], "30");
        assert_eq!(r.settings["motion_blur"], "off");
        assert_eq!(r.settings["global_illumination_quality"], "default");
        assert_eq!(r.options["pipeline_hold"], "drawn");
    }
}
