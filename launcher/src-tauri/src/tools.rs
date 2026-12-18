//! Ferramentas do launcher: cache, mods, backups de saves, zip de logs, histórico do benchmark.

use crate::util::{hidden_command, stamp_now};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub const TITLE_ID: &str = "7952987A";

/// The data folder a picked folder stands for: a SANJAKE install (`bin\sanjake.exe` -> its `data`),
/// a data folder (holding the title's folder), the title's folder, its `saves` folder (its parent's
/// parent), else the folder itself.
pub fn data_of(picked: &Path) -> PathBuf {
    let picked = PathBuf::from(picked.display().to_string().trim().trim_end_matches(['\\', '/']));
    if picked.join(TITLE_ID).is_dir() {
        picked
    } else if picked.join("data").join(TITLE_ID).is_dir() {
        picked.join("data")
    } else if picked.file_name().is_some_and(|n| n.eq_ignore_ascii_case(TITLE_ID)) {
        picked.parent().map_or(picked.clone(), Path::to_path_buf)
    } else if picked.file_name().is_some_and(|n| n.eq_ignore_ascii_case("saves"))
        && picked.parent().and_then(|p| p.file_name()).is_some_and(|n| n.eq_ignore_ascii_case(TITLE_ID))
    {
        picked.parent().and_then(Path::parent).map_or(picked.clone(), Path::to_path_buf)
    } else if picked.join("bin").join("sanjake.exe").is_file() {
        picked.join("data")
    } else {
        picked
    }
}

/// Whether one folder is the other or inside it.
pub fn nested(a: &Path, b: &Path) -> bool {
    let norm = |p: &Path| p.to_string_lossy().to_lowercase().trim_end_matches(['\\', '/']).replace('/', "\\") + "\\";
    let (a, b) = (norm(a), norm(b));
    a.starts_with(&b) || b.starts_with(&a)
}

fn walk_files(dir: &Path, count: &mut usize, newest: &mut Option<SystemTime>) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let p = e.path();
        let Ok(meta) = e.metadata() else { continue };
        if meta.is_dir() {
            walk_files(&p, count, newest);
        } else if meta.is_file() {
            *count += 1;
            if let Ok(t) = meta.modified() {
                if newest.is_none_or(|old| t > old) {
                    *newest = Some(t);
                }
            }
        }
    }
}

/// Save files under `<data>\<title>\saves` and the newest one's time.
pub fn saves_in(data_root: &Path) -> (usize, Option<SystemTime>) {
    let mut count = 0;
    let mut newest = None;
    walk_files(&data_root.join(TITLE_ID).join("saves"), &mut count, &mut newest);
    (count, newest)
}

/// Copies the old data folder (saves, settings, storage) into the newly chosen one.
pub fn copy_data(from: &Path, to: &Path) -> Result<(), String> {
    if !from.is_dir() {
        return Err(format!("Pasta de origem não encontrada: {}", from.display()));
    }
    copy_tree(from, to).map_err(|e| format!("Não foi possível copiar os saves: {e}"))
}

pub fn open_folder(path: &Path) -> Result<(), String> {
    fs::create_dir_all(path).ok();
    hidden_command("explorer.exe")
        .arg(path)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Não foi possível abrir {}: {e}", path.display()))
}

pub fn reveal_file(path: &Path) -> Result<(), String> {
    hidden_command("explorer.exe")
        .arg(format!("/select,{}", path.display()))
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Não foi possível abrir {}: {e}", path.display()))
}

pub fn open_url(url: &str) -> Result<(), String> {
    if !url.starts_with("https://github.com/FelipeGFA/sanjake/") {
        return Err("Endereço não permitido.".into());
    }
    hidden_command("rundll32.exe")
        .args(["url.dll,FileProtocolHandler", url])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Não foi possível abrir o endereço: {e}"))
}

pub fn cache_size(path: &Path) -> u64 {
    fn walk(dir: &Path) -> u64 {
        let Ok(entries) = fs::read_dir(dir) else { return 0 };
        let mut total = 0;
        for e in entries.flatten() {
            let p = e.path();
            let Ok(meta) = e.metadata() else { continue };
            if meta.is_dir() {
                total += walk(&p);
            } else {
                total += meta.len();
            }
        }
        total
    }
    if path.is_dir() { walk(path) } else { 0 }
}

pub fn clear_cache(path: &Path) -> Result<(), String> {
    if !path.is_dir() {
        return Ok(());
    }
    let entries = fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))?;
    for e in entries.flatten() {
        let p = e.path();
        let res = if p.is_dir() { fs::remove_dir_all(&p) } else { fs::remove_file(&p) };
        if let Err(err) = res {
            return Err(format!("{}: {err}", p.display()));
        }
    }
    Ok(())
}

pub fn game_pids() -> Vec<u32> {
    let me = std::process::id();
    hidden_command("tasklist.exe")
        .args(["/FI", "IMAGENAME eq sanjake.exe", "/FO", "CSV", "/NH"])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .lines()
                .filter_map(|line| {
                    let mut cols = line.split("\",\"");
                    let name = cols.next()?.trim_matches('"');
                    let pid = cols.next()?.trim_matches('"').parse::<u32>().ok()?;
                    (name.eq_ignore_ascii_case("sanjake.exe") && pid != me).then_some(pid)
                })
                .collect()
        })
        .unwrap_or_default()
}

pub fn game_running() -> bool {
    !game_pids().is_empty()
}

pub fn end_game() -> Result<(), String> {
    let pids = game_pids();
    // Pedido educado primeiro: o título termina o laço principal e o benchmark grava a rota ao sair.
    for pid in &pids {
        let _ = hidden_command("taskkill.exe")
            .args(["/PID", &pid.to_string()])
            .output();
    }
    for _ in 0..35 {
        if game_pids().is_empty() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    for pid in pids {
        let out = hidden_command("taskkill.exe")
            .args(["/PID", &pid.to_string(), "/F"])
            .output()
            .map_err(|e| format!("Não foi possível encerrar o jogo: {e}"))?;
        if !out.status.success() {
            return Err("Não foi possível encerrar o jogo.".into());
        }
    }
    for _ in 0..25 {
        if game_pids().is_empty() {
            return Ok(());
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    Err("Não deu para fechar o jogo. Feche o sanjake.exe no Gerenciador de Tarefas (Ctrl+Shift+Esc).".into())
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ModInfo {
    pub name: String,
    pub on: bool,
    pub size: u64,
}

fn mod_base_name(file_name: &str) -> Option<(String, bool)> {
    let lower = file_name.to_ascii_lowercase();
    for ext in [".dll", ".asi"] {
        if lower.ends_with(ext) {
            return Some((file_name.to_string(), true));
        }
        let off = format!("{ext}.off");
        if lower.ends_with(&off) {
            return Some((file_name[..file_name.len() - 4].to_string(), false));
        }
    }
    None
}

pub fn list_mods(root: &Path) -> Vec<ModInfo> {
    let dir = root.join("mods");
    let mut out = Vec::new();
    let Ok(entries) = fs::read_dir(&dir) else { return out };
    for e in entries.flatten() {
        let p = e.path();
        let Some(file_name) = p.file_name().map(|n| n.to_string_lossy().into_owned()) else { continue };
        let Some((name, on)) = mod_base_name(&file_name) else { continue };
        let size = e.metadata().map(|m| m.len()).unwrap_or(0);
        out.push(ModInfo { name, on, size });
    }
    // Um mod desligado e o ligado do mesmo nome não deveriam coexistir; o ligado ganha.
    out.sort_by(|a, b| a.name.to_ascii_lowercase().cmp(&b.name.to_ascii_lowercase()));
    out.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
    out
}

pub fn toggle_mod(root: &Path, name: &str, on: bool) -> Result<(), String> {
    let lower = name.to_ascii_lowercase();
    if name.contains('/') || name.contains('\\') || name.contains("..") || !(lower.ends_with(".dll") || lower.ends_with(".asi")) {
        return Err("Mod inválido.".into());
    }
    let dir = root.join("mods");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let current = dir.join(name);
    let off = dir.join(format!("{name}.off"));
    if on {
        if current.is_file() {
            return Ok(());
        }
        if off.is_file() {
            fs::rename(&off, &current).map_err(|e| format!("{name}: {e}"))?;
            return Ok(());
        }
    } else {
        if off.is_file() {
            return Ok(());
        }
        if current.is_file() {
            fs::rename(&current, &off).map_err(|e| format!("{name}: {e}"))?;
            return Ok(());
        }
    }
    Err(format!("{name}: arquivo não encontrado em mods\\"))
}

/// Copia a árvore de `from` para `to`.
fn copy_tree(from: &Path, to: &Path) -> std::io::Result<()> {
    fs::create_dir_all(to)?;
    for e in fs::read_dir(from)? {
        let e = e?;
        let p = e.path();
        if p.is_dir() {
            copy_tree(&p, &to.join(e.file_name()))?;
        } else {
            fs::copy(&p, to.join(e.file_name()))?;
        }
    }
    Ok(())
}

/// Backup dos saves antes de jogar (`backups/saves-<stamp>`), guardando os cinco últimos.
pub fn backup_saves(data_root: &Path, root: &Path) -> Result<Option<PathBuf>, String> {
    let title = data_root.join("7952987A");
    let parts = ["saves", "storage"];
    let present: Vec<&str> = parts.iter().copied().filter(|p| title.join(p).is_dir()).collect();
    if present.is_empty() {
        return Ok(None);
    }
    let backups = root.join("backups");
    fs::create_dir_all(&backups).map_err(|e| e.to_string())?;
    let stamp = stamp_now();
    let dest = backups.join(format!("saves-{stamp}"));
    for p in &present {
        copy_tree(&title.join(p), &dest.join(p)).map_err(|e| format!("backup de saves: {e}"))?;
    }
    prune_backups(&backups);
    Ok(Some(dest))
}

fn prune_backups(backups: &Path) {
    let Ok(entries) = fs::read_dir(backups) else { return };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_dir() && p.file_name().is_some_and(|n| n.to_string_lossy().starts_with("saves-")))
        .collect();
    dirs.sort();
    while dirs.len() > 5 {
        let _ = fs::remove_dir_all(dirs.remove(0));
    }
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xFFFF_FFFF;
    for &b in data {
        crc ^= u32::from(b);
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

struct ZipEntry {
    name: String,
    data: Vec<u8>,
}

fn write_zip_store(path: &Path, entries: &[ZipEntry]) -> std::io::Result<()> {
    let mut out = Vec::new();
    let mut central = Vec::new();
    for e in entries {
        let name = e.name.as_bytes();
        let crc = crc32(&e.data);
        let offset = out.len() as u32;
        let size = e.data.len() as u32;
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&20u16.to_le_bytes());
        out.extend_from_slice(&0x0800u16.to_le_bytes()); // UTF-8
        out.extend_from_slice(&0u16.to_le_bytes()); // store
        out.extend_from_slice(&0u16.to_le_bytes()); // time
        out.extend_from_slice(&0x21u16.to_le_bytes()); // date 1980-01-01
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&size.to_le_bytes());
        out.extend_from_slice(&(name.len() as u16).to_le_bytes());
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(name);
        out.extend_from_slice(&e.data);

        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&20u16.to_le_bytes()); // made by
        central.extend_from_slice(&20u16.to_le_bytes()); // version needed
        central.extend_from_slice(&0x0800u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0x21u16.to_le_bytes());
        central.extend_from_slice(&crc.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&size.to_le_bytes());
        central.extend_from_slice(&(name.len() as u16).to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u16.to_le_bytes());
        central.extend_from_slice(&0u32.to_le_bytes());
        central.extend_from_slice(&offset.to_le_bytes());
        central.extend_from_slice(name);
    }
    let central_offset = out.len() as u32;
    let central_size = central.len() as u32;
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&(entries.len() as u16).to_le_bytes());
    out.extend_from_slice(&central_size.to_le_bytes());
    out.extend_from_slice(&central_offset.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    fs::write(path, out)
}

fn redact(text: &str, username: &str) -> String {
    if username.is_empty() {
        return text.to_string();
    }
    let lower = text.to_ascii_lowercase();
    let needle = format!("\\users\\{}", username.to_ascii_lowercase());
    let slash_needle = format!("/users/{}", username.to_ascii_lowercase());
    let mut result = String::with_capacity(text.len());
    let mut i = 0;
    while i < text.len() {
        let rest_lower = &lower[i..];
        if rest_lower.starts_with(&needle) {
            result.push_str("\\Users\\<user>");
            i += needle.len();
        } else if rest_lower.starts_with(&slash_needle) {
            result.push_str("/Users/<user>");
            i += slash_needle.len();
        } else {
            let ch = text[i..].chars().next().unwrap();
            result.push(ch);
            i += ch.len_utf8();
        }
    }
    result
}

/// Gera `sanjake-logs-<stamp>.zip` na raiz com logs, options.ini e settings.ini/crashes.log (sem o usuário do Windows).
pub fn export_logs_zip(root: &Path, data_root: &Path) -> Result<PathBuf, String> {
    let username = std::env::var("USERNAME").unwrap_or_default();
    let mut entries: Vec<ZipEntry> = Vec::new();
    let mut add = |name: String, path: &Path| {
        if let Ok(bytes) = fs::read(path) {
            let text = crate::ini::decode(&bytes);
            let clean = redact(&text, &username);
            entries.push(ZipEntry { name, data: clean.into_bytes() });
        }
    };
    let logs = root.join("logs");
    if let Ok(read) = fs::read_dir(&logs) {
        let mut files: Vec<PathBuf> = read
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_file() && p.extension().is_some_and(|x| x.eq_ignore_ascii_case("log")))
            .collect();
        files.sort();
        for p in files {
            if let Some(n) = p.file_name().map(|n| n.to_string_lossy().into_owned()) {
                add(format!("logs/{n}"), &p);
            }
        }
    }
    add("options.ini".into(), &root.join("options.ini"));
    add("launcher-ui.ini".into(), &root.join("launcher-ui.ini"));
    add("launcher.ini".into(), &root.join("launcher.ini"));
    add("bindings.ini".into(), &root.join("bindings.ini"));
    let data_root_owned = data_root.to_path_buf();
    if data_root_owned.is_dir() {
        let mut collected: Vec<(String, PathBuf)> = Vec::new();
        fn collect(dir: &Path, base: &Path, out: &mut Vec<(String, PathBuf)>) {
            let Ok(read) = fs::read_dir(dir) else { return };
            for e in read.flatten() {
                let p = e.path();
                if p.is_dir() {
                    collect(&p, base, out);
                } else if let Some(n) = p.file_name().map(|n| n.to_string_lossy().into_owned()) {
                    if n.eq_ignore_ascii_case("settings.ini") || n.eq_ignore_ascii_case("crashes.log") {
                        let rel = p.strip_prefix(base).unwrap_or(&p).to_string_lossy().replace('\\', "/");
                        out.push((rel, p));
                    }
                }
            }
        }
        collect(&data_root_owned, &data_root_owned, &mut collected);
        collected.sort_by(|a, b| a.0.cmp(&b.0));
        for (rel, p) in collected {
            add(rel, &p);
        }
    }
    if entries.is_empty() {
        return Err("Ainda não há logs ou configurações para exportar. Inicie o jogo uma vez.".into());
    }
    let out = root.join(format!("sanjake-logs-{}.zip", stamp_now()));
    write_zip_store(&out, &entries).map_err(|e| format!("{}: {e}", out.display()))?;
    Ok(out)
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BenchmarkItem {
    pub route: u32,
    pub seconds: f64,
    pub modified_ms: u64,
}

fn route_number(path: &Path) -> Option<u32> {
    let name = path.file_name()?.to_string_lossy().to_ascii_lowercase();
    let n = name.strip_prefix("route-")?.strip_suffix(".txt")?.parse::<u32>().ok()?;
    (n >= 1).then_some(n)
}

pub fn route_seconds(path: &Path) -> f64 {
    let text = crate::ini::read_text_or_empty(path);
    text.lines()
        .rev()
        .find_map(|line| line.trim().strip_prefix("end ").and_then(|v| v.trim().parse::<u64>().ok()))
        .map(|micros| micros as f64 / 1_000_000.0)
        .unwrap_or(0.0)
}

/// As rotas gravadas ou fornecidas (data\benchmark e bin\benchmark), uma por número, a do
/// data folder ganhando da fornecida; ordenadas da mais nova para a mais antiga.
pub fn benchmark_routes(data_root: &Path, root: &Path) -> Vec<BenchmarkItem> {
    use std::collections::BTreeMap;
    let mut found: BTreeMap<u32, PathBuf> = BTreeMap::new();
    for folder in [root.join("bin").join("benchmark"), data_root.join("benchmark")] {
        let Ok(read) = fs::read_dir(&folder) else { continue };
        for entry in read.flatten() {
            let path = entry.path();
            if let Some(n) = route_number(&path) {
                found.insert(n, path);
            }
        }
    }
    let mut out: Vec<BenchmarkItem> = found
        .into_iter()
        .map(|(route, path)| {
            let seconds = route_seconds(&path);
            let modified_ms = fs::metadata(&path)
                .and_then(|m| m.modified())
                .ok()
                .and_then(|t| t.duration_since(SystemTime::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as u64)
                .unwrap_or(0);
            BenchmarkItem { route, seconds, modified_ms }
        })
        .collect();
    out.sort_by(|a, b| b.route.cmp(&a.route));
    out
}

pub fn benchmark_route_exists(data_root: &Path, root: &Path, route: u32) -> bool {
    route >= 1
        && (data_root.join("benchmark").join(format!("route-{route}.txt")).is_file()
            || root.join("bin").join("benchmark").join(format!("route-{route}.txt")).is_file())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zip_writer_produces_a_valid_archive() {
        let dir = std::env::temp_dir().join(format!("sanjake-zip-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("a.zip");
        write_zip_store(&path, &[ZipEntry { name: "a.txt".into(), data: b"hello".to_vec() }]).unwrap();
        let bytes = fs::read(&path).unwrap();
        assert_eq!(&bytes[0..4], &[0x50, 0x4b, 0x03, 0x04]);
        assert!(bytes.windows(5).any(|w| w == b"hello"));
        assert_eq!(crc32(b"hello"), 0x3610_A686);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn redaction_removes_user_name_both_slashes() {
        let r = redact(r"C:\Users\Felipe\file and /Users/felipe/x", "Felipe");
        assert_eq!(r, r"C:\Users\<user>\file and /Users/<user>/x");
    }

    #[test]
    fn mods_toggle_renames_and_lists() {
        let dir = std::env::temp_dir().join(format!("sanjake-mods-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("mods")).unwrap();
        fs::write(dir.join("mods").join("foo.dll"), b"x").unwrap();
        let list = list_mods(&dir);
        assert_eq!(list.len(), 1);
        assert!(list[0].on && list[0].name == "foo.dll");
        toggle_mod(&dir, "foo.dll", false).unwrap();
        assert!(dir.join("mods").join("foo.dll.off").is_file());
        assert!(!list_mods(&dir)[0].on);
        toggle_mod(&dir, "foo.dll", true).unwrap();
        assert!(dir.join("mods").join("foo.dll").is_file());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn benchmark_routes_list_data_over_package_newest_first() {
        let d = std::env::temp_dir().join(format!("sanjake-bench-routes-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let data = d.join("data");
        let root = d.join("root");
        fs::create_dir_all(data.join("benchmark")).unwrap();
        fs::create_dir_all(root.join("bin").join("benchmark")).unwrap();
        fs::write(
            root.join("bin").join("benchmark").join("route-1.txt"),
            "sanjake-benchmark-route 2\nshot 0 0 0 0 0 0 0 50 0 0 0\nshot 1 0 0 0 0 0 0 50 0 0 0\nend 4000000\n",
        )
        .unwrap();
        fs::write(
            data.join("benchmark").join("route-2.txt"),
            "sanjake-benchmark-route 2\nshot 0 0 0 0 0 0 0 50 0 0 0\nshot 1 0 0 0 0 0 0 50 0 0 0\nend 12500000\n",
        )
        .unwrap();
        let list = benchmark_routes(&data, &root);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].route, 2);
        assert_eq!(list[0].seconds, 12.5);
        assert_eq!(list[1].route, 1);
        assert_eq!(list[1].seconds, 4.0);
        assert!(benchmark_route_exists(&data, &root, 1));
        assert!(benchmark_route_exists(&data, &root, 2));
        assert!(!benchmark_route_exists(&data, &root, 3));
        // A data-folder route wins over the package's one of the same number.
        fs::write(
            data.join("benchmark").join("route-1.txt"),
            "sanjake-benchmark-route 2\nshot 0 0 0 0 0 0 0 50 0 0 0\nshot 1 0 0 0 0 0 0 50 0 0 0\nend 9000000\n",
        )
        .unwrap();
        let list = benchmark_routes(&data, &root);
        assert_eq!(list.iter().find(|r| r.route == 1).unwrap().seconds, 9.0);
        let _ = fs::remove_dir_all(&d);
    }

    #[test]
    fn data_folder_picked_resolves_and_counts_saves() {
        let d = std::env::temp_dir().join(format!("sanjake-data-of-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        let install = d.join("SANJAKE-1.0");
        fs::create_dir_all(install.join("data").join(TITLE_ID).join("saves").join("slot")).unwrap();
        fs::create_dir_all(install.join("bin")).unwrap();
        fs::write(install.join("bin").join("sanjake.exe"), "").unwrap();
        fs::write(install.join("data").join(TITLE_ID).join("saves").join("slot").join("s1"), b"x").unwrap();
        let data = install.join("data");
        assert_eq!(data_of(&install), data);
        assert_eq!(data_of(&data), data);
        assert_eq!(data_of(&data.join(TITLE_ID)), data);
        assert_eq!(data_of(&data.join(TITLE_ID).join("saves")), data);
        assert_eq!(data_of(&PathBuf::from(format!("{}\\", data.display()))), data);
        let empty = d.join("Saves");
        fs::create_dir_all(&empty).unwrap();
        assert_eq!(data_of(&empty), empty);
        let fresh = d.join("SANJAKE-1.1");
        fs::create_dir_all(fresh.join("bin")).unwrap();
        fs::write(fresh.join("bin").join("sanjake.exe"), "").unwrap();
        assert_eq!(data_of(&fresh), fresh.join("data"));
        assert_eq!(saves_in(&data).0, 1);
        assert_eq!(saves_in(&empty).0, 0);
        assert!(nested(&data, &data.join(TITLE_ID)));
        assert!(!nested(&data, &d.join("Saves")));
        let _ = fs::remove_dir_all(&d);
    }
}
