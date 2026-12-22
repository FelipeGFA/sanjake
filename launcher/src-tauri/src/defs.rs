//! Metadados das opções: lidos dos arquivos que o SANJAKE já usava
//! (`bin/sanjake-settings.txt` e `bin/sanjake-engine.ps1`) e as opções extras do launcher.

use serde::Serialize;
use std::collections::BTreeMap;
use std::path::Path;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Def {
    pub key: String,
    pub label: String,
    pub choices: Vec<String>,
    pub hint: String,
    pub section: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub experimental: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PackDef {
    pub key: String,
    pub label: String,
    pub id: String,
    pub hint: String,
}

fn section_for_setting(key: &str) -> String {
    if matches!(key, "exposure" | "scaling_mode" | "taa" | "motion_blur_limit" | "motion_blur_scale" | "gamma" | "sync_interval") {
        return "Imagem".into();
    }
    let world = [
        "water", "tree", "grass", "vehicle", "distance", "hair", "fur", "texture", "weather", "weapon", "object", "lod", "imposter",
    ];
    if world.iter().any(|w| key.contains(w)) {
        "Mundo".into()
    } else {
        "Qualidade".into()
    }
}

pub fn load_settings_defs(root: &Path) -> Vec<Def> {
    let text = crate::ini::read_text_or_empty(&root.join("bin").join("sanjake-settings.txt"));
    let mut out = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let parts: Vec<&str> = line.split('|').collect();
        if parts.len() < 4 {
            continue;
        }
        let key = parts[0].trim().to_ascii_lowercase();
        let label = parts[1].trim().to_string();
        let choices: Vec<String> = parts[2].split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
        let hint = parts[3..].join("|").trim().to_string();
        let section = section_for_setting(&key);
        let experimental = section != "Imagem";
        out.push(Def { key, label, choices, hint, section, experimental });
    }
    out
}

fn parse_quoted_items(rhs: &str) -> Vec<String> {
    let s = rhs.trim().trim_end_matches('\r');
    if let Some(rest) = s.strip_prefix('\'') {
        if let Some(inner) = rest.strip_suffix('\'') {
            return inner.split("','").map(|p| p.to_string()).collect();
        }
    }
    Vec::new()
}

pub fn load_engine_defs(root: &Path) -> (Vec<Def>, Vec<PackDef>) {
    let text = crate::ini::read_text_or_empty(&root.join("bin").join("sanjake-engine.ps1"));
    let mut defs = Vec::new();
    let mut packs = Vec::new();
    let mut section = "";
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('$') && line.contains("= [ordered]@{") {
            section = if line.contains("engineSettings") {
                "engine"
            } else if line.contains("storePacks") {
                "packs"
            } else {
                ""
            };
            continue;
        }
        if section.is_empty() || line == "}" || line.is_empty() || line.starts_with('#') {
            if line == "}" {
                section = "";
            }
            continue;
        }
        let Some((key, rhs)) = line.split_once('=') else { continue };
        let key = key.trim().to_ascii_lowercase();
        if key.is_empty() || !key.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') {
            continue;
        }
        let items = parse_quoted_items(rhs);
        if section == "engine" && items.len() >= 4 {
            let mut choices: Vec<String> = items[2].split(',').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
            if !choices.iter().any(|c| c.eq_ignore_ascii_case("default")) {
                choices.insert(0, "default".into());
            }
            defs.push(Def {
                key,
                label: items[1].clone(),
                choices,
                hint: items[3].clone(),
                section: items[0].clone(),
                experimental: false,
            });
        } else if section == "packs" && items.len() >= 3 {
            packs.push(PackDef {
                key,
                label: items[0].clone(),
                id: items[1].clone(),
                hint: items[2].clone(),
            });
        }
    }
    (defs, packs)
}

fn def(key: &str, label: &str, choices: &[&str], hint: &str, section: &str) -> Def {
    Def {
        key: key.into(),
        label: label.into(),
        choices: choices.iter().map(|s| (*s).to_string()).collect(),
        hint: hint.into(),
        section: section.into(),
        experimental: false,
    }
}

pub fn runtime_defs() -> Vec<Def> {
    let mut waits = vec!["full".to_string(), "8".into(), "4".into()];
    for n in 1..=99 {
        if n != 4 && n != 8 {
            waits.push(n.to_string());
        }
    }
    let num_range = |from: u32, to: u32| -> Vec<String> { (from..=to).map(|n| n.to_string()).collect() };
    let mut sub = vec!["default".to_string()];
    sub.extend(num_range(1, 16));
    let mut bg = vec!["default".to_string()];
    bg.extend(num_range(1, 32));
    let mut threads = vec!["default".to_string(), "max".into(), "low".into(), "medium".into(), "high".into()];
    threads.extend(num_range(1, 32));
    let kept = vec!["default".to_string(), "64".into(), "128".into(), "256".into(), "512".into(), "1024".into(), "2048".into()];
    let mut out = vec![
        def("card_budget", "Limite de VRAM", &["default"], "Teto do orçamento de VRAM em MB. Mínimo de 512 MB. Deixe em branco para usar o orçamento do sistema.", "Memória e áudio"),
        def(
            "stream_budget",
            "Streaming (MB)",
            &["default", "1000", "1500", "2000", "2500", "3000", "3500", "4000", "5000", "6000", "8000"],
            "Limita a memória de streaming para texturas e geometria. Um limite baixo demais pode causar recargas frequentes.",
            "Memória e áudio",
        ),
        def("kept_mips_mb", "Mips mantidos (MB)", &kept.iter().map(String::as_str).collect::<Vec<_>>(), "Limita a memória reservada para manter níveis de detalhe das texturas na GPU.", "Memória e áudio"),
        def("subrender_workers", "Threads de renderização", &sub.iter().map(String::as_str).collect::<Vec<_>>(), "Define quantas threads gravam comandos de renderização em paralelo.", "Memória e áudio"),
        def("pipeline_bg_threads", "Compilação em segundo plano", &bg.iter().map(String::as_str).collect::<Vec<_>>(), "Controla quantas threads compilam pipelines enquanto o jogo já está rodando.", "Memória e áudio"),
        def("audio_gain", "Ganho de áudio", &["default", "0", "0.25", "0.5", "0.75", "1", "1.25", "1.5", "2", "3", "4"], "Multiplica o nível do áudio no processamento de som. O valor 1 mantém o nível original.", "Memória e áudio"),
        def("audio_reverb", "Reverberação", &["on", "off"], "Controla a convolução de áudio usada para reproduzir reverberação.", "Memória e áudio"),
        def("gpu_debug", "Diagnóstico da GPU", &["on", "off"], "Ativa o DRED para registrar dados de diagnóstico em falhas da GPU.", "GPU e CPU"),
        def("pipeline_wait", "Espera por pipeline", &waits.iter().map(String::as_str).collect::<Vec<_>>(), "Define quanto esperar por um pipeline ainda em compilação. Limitar o tempo pode deixar objetos ausentes por um quadro.", "GPU e CPU"),
        def("pipeline_hold", "Aguardar na partida", &["drawn", "all"], "Escolhe se o jogo aguarda todos os shaders ou só os usados antes. No segundo caso, os demais compilam em segundo plano.", "GPU e CPU"),
        def("fg_proxy", "Ritmo dos quadros", &["off", "on"], "Escolhe quem apresenta os quadros do FSR FG. A opção AMD pode reduzir rastros ou causar cintilação.", "GPU e CPU"),
        def("game_taa", "Serrilhado do jogo", &["auto", "keep"], "Decide se o TAA do jogo continua ativo com a reconstrução. Manter o TAA pode suavizar a imagem.", "GPU e CPU"),
        def("heap_first_lane", "Correção RX 6000", &["default", "on", "off"], "Faz a wave compartilhar um índice de descritor para contornar falhas em Radeon. Alterar recompila shaders.", "GPU e CPU"),
        def("fsr_fg_version", "Versão do FSR FG", &["default", "3.1", "4.0"], "Escolhe a versão do gerador de quadros FSR. A versão do reconstrutor é independente e fica em Imagem.", "GPU e CPU"),
        def("cpu_cores", "Núcleos da CPU", &["fast", "free", "title"], "Escolhe entre priorizar núcleos rápidos, deixar o Windows decidir ou usar a distribuição do jogo.", "GPU e CPU"),
        def("compile_threads", "Threads de compilação", &threads.iter().map(String::as_str).collect::<Vec<_>>(), "Limita as threads que compilam shaders na preparação inicial. Máximo usa toda a CPU disponível.", "GPU e CPU"),
        def("wave_lanes", "Largura da wave", &["default", "32", "64"], "Define o tamanho dos grupos de execução dos shaders. Mudar entre 32 e 64 exige nova tradução.", "GPU e CPU"),
        def("skip_intro", "Pular introdução ao jogar", &["on", "off"], "Inicia com o argumento que pula a introdução. Desligue para assistir ao vídeo inicial.", "Jogo"),
        def("perf_overlay", "Painel F9  •  0 desliga, 1 médio", &["small", "0", "1", "full"], "Escolhe o painel ao iniciar. Zero oculta, Compacto reduz os dados, 1 mostra o painel médio e Completo amplia os detalhes.", "Ferramentas"),
        def("card_times", "CardTimes no log", &["off", "on"], "Grava tempos de execução da GPU no log para investigar pausas e desempenho.", "Ferramentas"),
        def("mods", "Carregar mods DLL / ASI", &["on", "off"], "Permite carregar DLLs e arquivos ASI das pastas de mods. Esses arquivos executam código local.", "Ferramentas"),
        def("shader_replace", "Substituições de shaders", &["on", "off"], "Usa os shaders DXIL instalados quando há substituição compatível. Desligar usa a tradução do jogo.", "Shaders"),
        def("mesh_counts", "Contagem de mesh shaders", &["default", "exact"], "O modo exato usa as contagens solicitadas pelo mesh shader quando possível, em vez dos máximos declarados.", "Shaders"),
        def("heap_nonuniform", "Índices não uniformes", &["default", "on", "off"], "Permite índices de descritores diferentes entre as linhas da wave. A alteração recompila shaders.", "Shaders"),
        def("no_live_quads", "Quads • desativação", &["default", "off", "all"], "Aplica uma tradução alternativa a shaders associados a falhas em Radeon. Aplicar a todos pode prolongar muito a compilação.", "Shaders"),
        def("amd_leave_out", "Exclusões AMD", &["default", "on", "off"], "Omite shaders selecionados para contornar falhas na RX 9000. Padrão aplica a exclusão conforme a GPU.", "Shaders"),
        def("byte_views", "Byte views", &["default", "off"], "Envia SANJAKE_BYTE_VIEWS=0 ao desligar. Não foi confirmado que esta versão do jogo leia a opção.", "Shaders"),
        def("defer_discards", "Adiar descartes", &["off", "on"], "Adia descartes de pixels para testar falhas ao entrar no mundo. Pode prolongar muito a compilação inicial.", "Shaders"),
        def("fg_hudless", "Frame generation sem HUD", &["off", "on"], "Evita incluir a interface nos quadros gerados para reduzir rastros. Há relato de falha em cena com essa opção ativa.", "Shaders"),
    ];
    let _ = &mut out;
    out
}

fn allowed_new(key: &str) -> Option<&'static [&'static str]> {
    Some(match key {
        "window_mode" => &["default", "borderless", "fullscreen", "windowed"],
        "screen_size" => &["on", "off"],
        "fg_backend" => &["default", "ngx", "streamline"],
        "dlss_version" => &["newest", "310.5.3", "3.7.20"],
        "amd_texture_distance" => &["on", "off"],
        "audio_lock" => &["auto", "on", "off"],
        "weather_fix" => &["on", "off"],
        "priority" => &["on", "off"],
        "mmcss" => &["on", "off"],
        "pipelines_all" => &["on", "off"],
        "sdl_pads" => &["on", "off"],
        "rt_omm" => &["on", "off"],
        "xess_fg" => &["off", "2", "3", "4"],
        _ => return None,
    })
}

fn valid_choice(choices: &[String], value: &str) -> Option<String> {
    if value.eq_ignore_ascii_case("default") && choices.iter().any(|c| c.eq_ignore_ascii_case("default")) {
        return Some("default".into());
    }
    choices.iter().find(|c| c.eq_ignore_ascii_case(value)).cloned()
}

/// Valida e normaliza as opções de `options.ini` antes de gravar.
pub fn validate_options(
    options: &BTreeMap<String, String>,
    engine: &[Def],
    runtime: &[Def],
    packs: &[PackDef],
) -> Result<BTreeMap<String, String>, String> {
    let mut out = options.clone();
    for (key, value) in out.clone() {
        let v = value.trim();
        if let Some(d) = engine.iter().find(|d| d.key == key) {
            if v.eq_ignore_ascii_case("default") {
                out.insert(key.clone(), "default".into());
                continue;
            }
            let Some(choice) = valid_choice(&d.choices, v) else {
                return Err(format!("{}: valor inválido para {}: {}", key, d.label, v));
            };
            out.insert(key.clone(), choice.to_ascii_lowercase());
            continue;
        }
        if let Some(d) = runtime.iter().find(|d| d.key == key) {
            if key == "card_budget" && !v.eq_ignore_ascii_case("default") {
                if v.is_empty() {
                    out.insert(key, "default".into());
                } else if v.bytes().all(|b| b.is_ascii_digit()) && matches!(v.parse::<u32>(), Ok(512..)) {
                    out.insert(key, v.to_string());
                } else {
                    return Err("Limite de VRAM inválido. Use pelo menos 512 MB ou deixe em branco.".into());
                }
                continue;
            }
            if key == "audio_reverb" {
                let Some(choice) = valid_choice(&d.choices, v) else {
                    return Err(format!("{}: use on ou off", key));
                };
                out.insert(key.clone(), choice);
                continue;
            }
            if v.eq_ignore_ascii_case("default") {
                out.insert(key.clone(), "default".into());
                continue;
            }
            let Some(choice) = valid_choice(&d.choices, v) else {
                return Err(format!("{}: valor inválido para {}: {}", key, d.label, v));
            };
            out.insert(key.clone(), choice.to_ascii_lowercase());
            continue;
        }
        if packs.iter().any(|p| p.key == key) {
            if !matches!(v.to_ascii_lowercase().as_str(), "on" | "off") {
                return Err(format!("{}: use on ou off", key));
            }
            out.insert(key.clone(), v.to_ascii_lowercase());
            continue;
        }
        if let Some(choices) = allowed_new(&key) {
            if !choices.iter().any(|c| c.eq_ignore_ascii_case(v)) {
                return Err(format!("{key}: valor inválido: {v}"));
            }
            out.insert(key.clone(), v.to_ascii_lowercase());
            continue;
        }
        match key.as_str() {
            "frame_rate" => {
                if v.eq_ignore_ascii_case("default") {
                    out.insert(key.clone(), "default".into());
                } else {
                    let n: u32 = v.parse().map_err(|_| format!("frame_rate: valor inválido: {v}"))?;
                    if !(15..=240).contains(&n) {
                        return Err(format!("frame_rate: use um número de 15 a 240: {v}"));
                    }
                    out.insert(key.clone(), n.to_string());
                }
            }
            "store_owned" => {
                let mut ids: Vec<String> = Vec::new();
                for piece in v.split(',') {
                    let id = piece.trim().to_ascii_uppercase();
                    if id.is_empty() {
                        continue;
                    }
                    if !id.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit()) {
                        return Err("Separe os IDs da loja por vírgulas. Use apenas letras e números.".into());
                    }
                    if !ids.contains(&id) {
                        ids.push(id);
                    }
                }
                out.insert(key.clone(), ids.join(","));
            }
            "extra" | "data_dir" | "cache_dir" | "extra_env" => {}
            "monitor" => {
                if v.is_empty() || v.contains('\n') || v.contains('\r') {
                    return Err("monitor: caminho inválido".into());
                }
            }
            "display_size" => {
                if !v.is_empty() {
                    let ok = v.split_once('x').is_some_and(|(w, h)| {
                        !w.is_empty() && !h.is_empty() && w.chars().all(|c| c.is_ascii_digit()) && h.chars().all(|c| c.is_ascii_digit())
                    });
                    if !ok {
                        return Err(format!("display_size: valor inválido: {v}"));
                    }
                }
            }
            "upscaler_scale" => {
                if !v.eq_ignore_ascii_case("default") {
                    let n: f64 = v.parse().map_err(|_| format!("upscaler_scale: valor inválido: {v}"))?;
                    if !(0.33..=1.0).contains(&n) {
                        return Err(format!("upscaler_scale: fora da faixa 0.33–1.0: {v}"));
                    }
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Valida variáveis extras (`NOME=valor; ...`), aceitando apenas o prefixo `SANJAKE_`.
pub fn normalize_extra_entries(value: &str) -> Result<String, String> {
    let mut out = Vec::new();
    for piece in value.split(';') {
        let piece = piece.trim();
        if piece.is_empty() {
            continue;
        }
        let Some((name, val)) = piece.split_once('=') else {
            return Err(format!("Variável inválida: {piece}. Use NOME=valor; NOME2=valor2"));
        };
        let name = name.trim().to_ascii_uppercase();
        let val = val.trim();
        if val.contains('\n') || val.contains('\r') || name.contains('\n') || name.contains('\r') {
            return Err(format!("Variável inválida: {piece}"));
        }
        let Some(rest) = name.strip_prefix("SANJAKE_") else {
            return Err(format!("{name}: use o prefixo SANJAKE_"));
        };
        if rest.is_empty() || !rest.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_') {
            return Err(format!("{name}: nome de variável inválido"));
        }
        out.push(format!("SANJAKE_{rest}={val}"));
    }
    Ok(out.join("; "))
}

/// Chaves centrais de `settings.ini` sempre gravadas quando o estado é salvo.
pub const CORE_SETTINGS: &[&str] = &[
    "language",
    "resolution",
    "frame_rate",
    "upscaler",
    "upscaler_mode",
    "upscaler_sharpening",
    "frame_generation",
    "frame_generator",
    "antilag2",
    "reflex",
    "texture_detail",
    "motion_blur",
    "first_person",
    "darner_mouse",
    "borderless",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_defs_are_parsed_and_grouped() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let defs = load_settings_defs(&root);
        assert!(defs.len() >= 80, "defs: {}", defs.len());
        let gamma = defs.iter().find(|d| d.key == "gamma").unwrap();
        assert_eq!(gamma.section, "Imagem");
        assert!(!gamma.experimental);
        let water = defs.iter().find(|d| d.key == "water_quality").unwrap();
        assert_eq!(water.section, "Mundo");
        assert!(water.experimental);
        let (engine, packs) = load_engine_defs(&root);
        assert_eq!(packs.len(), 2);
        let prompt = engine.iter().find(|d| d.key == "prompts").unwrap();
        assert_eq!(prompt.section, "Teclado");
        assert!(prompt.choices.contains(&"auto".to_string()));
    }

    #[test]
    fn vram_limit() {
        let runtime = runtime_defs();
        for (v, expected) in [("", Some("default")), ("default", Some("default")), ("512", Some("512")), ("6183", Some("6183")), ("511", None), ("512.5", None), ("4294967296", None)] {
            let options = BTreeMap::from([("card_budget".into(), v.to_string())]);
            let result = validate_options(&options, &[], &runtime, &[]);
            assert_eq!(result.as_ref().ok().map(|m| m["card_budget"].as_str()), expected);
        }
    }

    #[test]
    fn validation_normalizes_and_rejects_bad_values() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        let (engine, packs) = load_engine_defs(&root);
        let runtime = runtime_defs();
        let mut o = BTreeMap::new();
        o.insert("frame_rate".into(), "45".into());
        o.insert("store_owned".into(), "test123, 9pn4llbr8rch, TEST123".into());
        o.insert("window_mode".into(), "BORDERLESS".into());
        o.insert("xess_fg".into(), "3".into());
        let out = validate_options(&o, &engine, &runtime, &packs).unwrap();
        assert_eq!(out["store_owned"], "TEST123,9PN4LLBR8RCH");
        assert_eq!(out["window_mode"], "borderless");
        assert_eq!(out["xess_fg"], "3");
        o.insert("frame_rate".into(), "300".into());
        assert!(validate_options(&o, &engine, &runtime, &packs).is_err());
        o.insert("frame_rate".into(), "60".into());
        o.insert("xess_fg".into(), "5".into());
        assert!(validate_options(&o, &engine, &runtime, &packs).is_err());
        assert!(normalize_extra_entries("SANJAKE_FOO=1; SANJAKE_BAR=x y").is_ok());
        assert!(normalize_extra_entries("BAD=1").is_err());
    }
}
