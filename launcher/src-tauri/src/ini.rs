//! Leitura e escrita dos arquivos de configuração do SANJAKE, mantendo o formato
//! que o `launch.ps1`, o `sanjake.exe` e o F10 leem (linhas `chave = valor`).

use std::collections::BTreeMap;
use std::path::Path;

/// Texto de um arquivo: UTF-16 com BOM (como o Notepad/PowerShell 5 salvam) ou UTF-8 (com ou sem BOM).
pub fn decode(bytes: &[u8]) -> String {
    if bytes.starts_with(&[0xFF, 0xFE]) {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    if bytes.starts_with(&[0xFE, 0xFF]) {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    let rest = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    String::from_utf8_lossy(rest).into_owned()
}

pub fn read_text(path: &Path) -> Option<String> {
    std::fs::read(path).ok().map(|b| decode(&b))
}

pub fn read_text_or_empty(path: &Path) -> String {
    read_text(path).unwrap_or_default()
}

pub fn strip_bom(s: &str) -> &str {
    s.trim_start_matches('\u{FEFF}')
}

/// `options.ini` como o launcher antigo lia: comentários `;` e `#` fora da linha, chave minúscula.
pub fn parse_options(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for raw in text.lines() {
        let line = strip_bom(raw);
        let end = line.find([';', '#']).unwrap_or(line.len());
        let line = line[..end].trim();
        if line.is_empty() {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_ascii_lowercase();
            if !key.is_empty() {
                out.insert(key, v.trim().to_string());
            }
        }
    }
    out
}

/// Linhas com `chave = valor`; valores são preservados (inclusive `;`, usado nas variáveis extras).
pub fn parse_prefs(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for raw in text.lines() {
        let line = strip_bom(raw);
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with(';') || trimmed.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_ascii_lowercase();
            if !key.is_empty() {
                out.insert(key, v.trim().to_string());
            }
        }
    }
    out
}

/// `settings.ini`: `chave = valor`, seções `[picture]`/`[untested]`, comentários com `;`.
pub fn parse_settings(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for raw in text.lines() {
        let line = strip_bom(raw);
        let end = line.find(';').unwrap_or(line.len());
        let line = line[..end].trim();
        if line.is_empty() || line.starts_with('[') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            let key = k.trim().to_ascii_lowercase();
            if !key.is_empty() {
                out.insert(key, v.trim().to_string());
            }
        }
    }
    out
}

/// Confere `chave = ...` sem fatiar a linha em um byte no meio de um caractere UTF-8.
fn line_has_key(line: &str, key: &str) -> bool {
    let t = line.trim_start();
    t.get(..key.len()).is_some_and(|head| head.eq_ignore_ascii_case(key))
        && t.get(key.len()..).is_some_and(|rest| rest.trim_start().starts_with('='))
}

/// Atualiza/insere `chave = valor` mantendo as demais linhas (comentários, chaves desconhecidas).
pub fn upsert_lines(lines: &mut Vec<String>, key: &str, value: &str) {
    let line = format!("{key} = {value}");
    let mut at = None;
    for (i, l) in lines.iter().enumerate() {
        if line_has_key(l, key) {
            at = Some(i);
            break;
        }
    }
    match at {
        Some(i) => lines[i] = line,
        None => lines.append(&mut vec![line]),
    }
}

fn split_keep_lines(text: &str) -> Vec<String> {
    text.lines().map(|l| l.trim_end_matches('\r').to_string()).collect()
}

fn write_crlf(path: &Path, lines: &[String]) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut text = lines.join("\r\n");
    if !text.is_empty() {
        text.push_str("\r\n");
    }
    std::fs::write(path, text.as_bytes())
}

pub fn write_options(path: &Path, values: &BTreeMap<String, String>) -> std::io::Result<()> {
    let mut lines = split_keep_lines(&read_text_or_empty(path));
    if lines.is_empty() {
        lines.push("; SANJAKE - opções de inicialização".to_string());
    }
    for (k, v) in values {
        upsert_lines(&mut lines, &k.to_ascii_lowercase(), v);
    }
    write_crlf(path, &lines)
}

pub fn write_prefs(path: &Path, values: &BTreeMap<String, String>) -> std::io::Result<()> {
    let mut lines = split_keep_lines(&read_text_or_empty(path));
    if lines.is_empty() {
        lines.push("; SANJAKE - preferências do launcher (launcher-ui.ini)".to_string());
    }
    for (k, v) in values {
        upsert_lines(&mut lines, &k.to_ascii_lowercase(), v);
    }
    write_crlf(path, &lines)
}

fn section_for(experimental: bool) -> &'static str {
    if experimental {
        "[untested]"
    } else {
        "[picture]"
    }
}

/// Grava `settings.ini` como o launcher antigo: chaves novas vão para `[picture]` ou
/// `[untested]` (experimentais), as existentes são atualizadas mantendo o resto do arquivo.
pub fn write_settings<F: Fn(&str) -> bool>(
    path: &Path,
    values: &BTreeMap<String, String>,
    core: &[&str],
    experimental: F,
) -> std::io::Result<()> {
    let mut lines = split_keep_lines(&read_text_or_empty(path));
    let existed = !lines.is_empty();
    if !existed {
        lines.push("[picture]".to_string());
    }
    let existing_keys: Vec<String> = parse_settings(&lines.join("\n")).into_keys().collect();
    for (k, v) in values {
        let key = k.to_ascii_lowercase();
        let is_core = core.contains(&key.as_str());
        let existed_key = existing_keys.iter().any(|x| x == &key);
        if !is_core && v == "default" && !existed_key {
            continue;
        }
        let line = format!("{key} = {v}");
        let mut at = None;
        for (i, l) in lines.iter().enumerate() {
            if line_has_key(l, &key) {
                at = Some(i);
                break;
            }
        }
        if let Some(i) = at {
            lines[i] = line;
            continue;
        }
        let sect = section_for(experimental(&key));
        // Insere logo depois do cabeçalho da seção (como o launcher anterior fazia).
        let mut header = None;
        for (i, l) in lines.iter().enumerate() {
            if l.trim().eq_ignore_ascii_case(sect) {
                header = Some(i);
                break;
            }
        }
        match header {
            Some(i) => lines.insert(i + 1, line),
            None => {
                lines.insert(0, line);
                lines.insert(0, sect.to_string());
            }
        }
    }
    write_crlf(path, &lines)
}

/// Chaves de teclado aceitas pelo `sanjake` (Darner), como no launcher anterior.
pub fn valid_key(name: &str) -> bool {
    matches!(
        name,
        "Space" | "Enter" | "Esc" | "Tab" | "Shift" | "Ctrl" | "Alt" | "Backspace" | "Up" | "Down" | "Left" | "Right"
            | "Mouse1" | "Mouse2" | "Mouse3" | "Mouse4" | "Mouse5"
    ) || (name.len() == 1 && name.as_bytes()[0].is_ascii_alphanumeric())
}

pub const BINDING_NAMES: &[(&str, &str)] = &[
    ("MoveUp", "Avançar"),
    ("MoveDown", "Recuar"),
    ("MoveLeft", "Esquerda"),
    ("MoveRight", "Direita"),
    ("RT", "RT (gatilho direito)"),
    ("LT", "LT (gatilho esquerdo)"),
    ("A", "A button"),
    ("B", "B button"),
    ("X", "X button"),
    ("Y", "Y button"),
    ("LB", "LB (ombro esquerdo)"),
    ("RB", "RB (ombro direito)"),
    ("LS", "Analógico esquerdo"),
    ("RS", "Analógico direito"),
    ("Menu", "Menu button"),
    ("View", "View button"),
    ("DpadUp", "D-pad up"),
    ("DpadDown", "D-pad down"),
    ("DpadLeft", "D-pad left"),
    ("DpadRight", "D-pad right"),
];

pub fn parse_bindings(text: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for raw in text.lines() {
        let line = strip_bom(raw);
        let line = match line.find('#') {
            Some(i) => &line[..i],
            None => line,
        };
        let Some((k, v)) = line.split_once('=') else { continue };
        let key = k.trim();
        if key.is_empty() || key.starts_with(';') {
            continue;
        }
        // Só os controles conhecidos, na grafia do arquivo.
        if let Some((name, _)) = BINDING_NAMES.iter().find(|(n, _)| *n == key) {
            out.insert((*name).to_string(), v.trim().to_string());
        }
    }
    for (name, _) in BINDING_NAMES {
        out.entry((*name).to_string()).or_default();
    }
    out
}

pub fn validate_bindings(bindings: &BTreeMap<String, String>) -> Result<(), String> {
    for (name, _) in BINDING_NAMES {
        let Some(value) = bindings.get(*name) else { continue };
        let keys: Vec<&str> = value.split(',').map(str::trim).filter(|k| !k.is_empty()).collect();
        let bad: Vec<&str> = keys.iter().copied().filter(|k| !valid_key(k)).collect();
        if !bad.is_empty() {
            let label = BINDING_NAMES.iter().find(|(n, _)| n == name).map(|(_, l)| *l).unwrap_or(name);
            return Err(format!("{label}: não é uma tecla: {}", bad.join(", ")));
        }
    }
    Ok(())
}

pub fn write_bindings(path: &Path, bindings: &BTreeMap<String, String>, write_when_empty: bool) -> std::io::Result<()> {
    let any = bindings.values().any(|v| !v.trim().is_empty());
    if !write_when_empty && !any {
        return Ok(());
    }
    let mut lines = split_keep_lines(&read_text_or_empty(path));
    if lines.is_empty() {
        lines.push("# Keys for mouse and keyboard as in Darner (darner_mouse = on in options.ini).".to_string());
    }
    for (name, _) in BINDING_NAMES {
        let value = bindings.get(*name).cloned().unwrap_or_default();
        let keys: Vec<&str> = value.split(',').map(str::trim).filter(|k| !k.is_empty()).collect();
        let set = format!("{name} = {}", keys.join(", "));
        let mut at = None;
        for (i, l) in lines.iter().enumerate() {
            if line_has_key(l, name) {
                at = Some(i);
                break;
            }
        }
        match at {
            Some(i) => lines[i] = set,
            None => lines.push(set),
        }
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut text = lines.join("\r\n");
    text.push_str("\r\n");
    std::fs::write(path, text.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn options_comments_and_case_are_read() {
        let o = parse_options("\u{FEFF}; comment\r\n  Frame_Rate = Default # x\r\nstream_budget=3000\r\n");
        assert_eq!(o.get("frame_rate").map(String::as_str), Some("Default"));
        assert_eq!(o.get("stream_budget").map(String::as_str), Some("3000"));
    }

    #[test]
    fn prefs_keep_semicolons_in_values() {
        let p = parse_prefs("extra = SANJAKE_X=1; SANJAKE_Y=2\n; comment\nclose_on_play = off\n");
        assert_eq!(p.get("extra").map(String::as_str), Some("SANJAKE_X=1; SANJAKE_Y=2"));
        assert_eq!(p.get("close_on_play").map(String::as_str), Some("off"));
    }

    #[test]
    fn settings_update_keeps_comments_and_groups_new_keys() {
        let dir = std::env::temp_dir().join(format!("sanjake-ini-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.ini");
        std::fs::write(&path, "[picture]\n; keep\nresolution = 1920x1080\n").unwrap();
        let mut values = BTreeMap::new();
        values.insert("resolution".into(), "2560x1440".into());
        values.insert("gamma".into(), "20".into());
        values.insert("texture_quality".into(), "high".into());
        values.insert("untouched".into(), "default".into());
        write_settings(&path, &values, &["resolution"], |k| k != "gamma" && k != "resolution").unwrap();
        let text = read_text(&path).unwrap();
        assert!(text.contains("; keep"));
        assert!(text.contains("resolution = 2560x1440"));
        assert!(text.contains("gamma = 20"));
        assert!(text.contains("[untested]"));
        assert!(text.contains("texture_quality = high"));
        assert!(!text.contains("untouched"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn bindings_validate_key_names_and_preserve_comments() {
        let mut b = BTreeMap::new();
        b.insert("A".into(), "Shift, Enter".into());
        b.insert("B".into(), "Mouse1".into());
        b.insert("MoveUp".into(), "NotAKey".into());
        assert!(validate_bindings(&b).is_err());
        b.insert("MoveUp".into(), "W".into());
        assert!(validate_bindings(&b).is_ok());
    }

    #[test]
    fn utf16_and_bom_text_is_decoded() {
        let utf16 = [0xFF, 0xFE, b'a', 0, b'=', 0, b'1', 0, b'\n', 0];
        assert_eq!(decode(&utf16), "a=1\n");
        assert!(valid_key("Space") && valid_key("A") && valid_key("Mouse5"));
        assert!(!valid_key("Mouse6") && !valid_key("AB"));
    }

    #[test]
    fn key_matching_never_slices_inside_utf8() {
        let line = "; opções de inicialização çãéíóú";
        for n in 1..=40 {
            assert!(!line_has_key(line, &"x".repeat(n)), "n={n}");
        }
        assert!(line_has_key("  Frame_Rate = 60", "frame_rate"));
        assert!(line_has_key("A = Shift", "A"));
        assert!(!line_has_key("AB = 1", "A"));
    }

    #[test]
    fn writes_survive_accented_headers_inside_multibyte_boundaries() {
        let dir = std::env::temp_dir().join(format!("sanjake-ini-utf8-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let options = dir.join("options.ini");
        let mut o = BTreeMap::new();
        o.insert("store_vice_city".into(), "on".into());
        write_options(&options, &o).unwrap();
        let text = read_text(&options).unwrap();
        assert!(text.contains("opções de inicialização"));
        assert!(text.contains("store_vice_city = on"));

        let prefs = dir.join("launcher-ui.ini");
        let mut p = BTreeMap::new();
        p.insert("chave_com_18_bytes".into(), "on".into());
        write_prefs(&prefs, &p).unwrap();
        assert!(read_text(&prefs).unwrap().contains("chave_com_18_bytes = on"));

        let settings = dir.join("settings.ini");
        std::fs::write(&settings, "[picture]\n; çç\nresolution = 1920x1080\n").unwrap();
        let mut s = BTreeMap::new();
        s.insert("abc".into(), "on".into());
        write_settings(&settings, &s, &[], |_| false).unwrap();
        assert!(read_text(&settings).unwrap().contains("abc = on"));

        let bindings = dir.join("bindings.ini");
        std::fs::write(&bindings, ";x ç\r\n").unwrap();
        let mut b = BTreeMap::new();
        b.insert("A".into(), "W".into());
        write_bindings(&bindings, &b, true).unwrap();
        assert!(read_text(&bindings).unwrap().contains("A = W"));

        let _ = std::fs::remove_dir_all(&dir);
    }
}
