#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod defs;
mod deps;
mod hw;
mod ini;
mod profiles;
mod tools;
mod util;

use defs::{Def, PackDef};
use hw::Hardware;
use ini::BINDING_NAMES;
use profiles::ChangeSet;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::State;
use tools::{BenchEntry, ModInfo};

struct Launcher {
    root: PathBuf,
    hardware: Mutex<Option<Hardware>>,
}

impl Launcher {
    fn hardware(&self) -> Hardware {
        let mut guard = self.hardware.lock().unwrap();
        if guard.is_none() {
            *guard = Some(hw::detect());
        }
        guard.clone().unwrap_or_default()
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Paths {
    root: String,
    game_dir: String,
    data_dir: String,
    cache_dir: String,
    settings_file: String,
    options_file: String,
    bindings_file: String,
    launcher_ini: String,
    prefs_file: String,
    logs_dir: String,
    mods_dir: String,
    backups_dir: String,
    shader_replace_dir: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Status {
    game_exe_state: String,
    game_exe_bytes: u64,
    sanjake_exe: bool,
    agility: bool,
    fsr: bool,
    dlss: bool,
    dlss_rr: bool,
    xess: bool,
    sdl: bool,
    streamline: bool,
    shader_count: usize,
    benchmark_ready: bool,
    cache_exists: bool,
    settings_exists: bool,
    benchmark_history: Vec<BenchEntry>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct Bootstrap {
    root: String,
    game_dir: String,
    console: String,
    options: BTreeMap<String, String>,
    settings: BTreeMap<String, String>,
    bindings: BTreeMap<String, String>,
    prefs: BTreeMap<String, String>,
    hardware: Hardware,
    settings_defs: Vec<Def>,
    engine_defs: Vec<Def>,
    runtime_defs: Vec<Def>,
    store_packs: Vec<PackDef>,
    binding_names: Vec<(&'static str, &'static str)>,
    paths: Paths,
    status: Status,
    mods: Vec<ModInfo>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SavePayload {
    options: BTreeMap<String, String>,
    settings: BTreeMap<String, String>,
    bindings: BTreeMap<String, String>,
    prefs: BTreeMap<String, String>,
    console: String,
    game_dir: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct DataDirChange {
    pref: String,
    data_dir: String,
    previous: String,
    changed: bool,
    new_saves: usize,
    old_saves: usize,
    newest_ms: Option<u64>,
}

fn find_root() -> PathBuf {
    if let Ok(p) = std::env::var("SANJAKE_ROOT") {
        let p = PathBuf::from(p);
        if !p.as_os_str().is_empty() {
            return p;
        }
    }
    let looks_right = |p: &Path| p.join("bin").join("sanjake-settings.txt").is_file() || p.join("bin").join("sanjake.exe").is_file();
    if let Ok(cwd) = std::env::current_dir() {
        for p in cwd.ancestors() {
            if looks_right(p) {
                return p.to_path_buf();
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        for p in exe.ancestors().skip(1) {
            if looks_right(p) {
                return p.to_path_buf();
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn default_prefs() -> BTreeMap<String, String> {
    let mut p = BTreeMap::new();
    p.insert("close_on_play".into(), "off".into());
    p.insert("memory_check".into(), "on".into());
    p.insert("save_backup".into(), "on".into());
    p.insert("quality_ultra".into(), "off".into());
    p.insert("extra".into(), String::new());
    p.insert("data_dir".into(), String::new());
    p.insert("cache_dir".into(), String::new());
    p
}

fn local_app_data() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_else(std::env::temp_dir)
}

fn resolve_data_root(prefs: &BTreeMap<String, String>) -> PathBuf {
    let custom = prefs.get("data_dir").map(|s| s.trim()).unwrap_or("");
    if !custom.is_empty() {
        return PathBuf::from(custom);
    }
    local_app_data().join("sanjake").join("data")
}

fn resolve_cache_root(prefs: &BTreeMap<String, String>) -> PathBuf {
    let custom = prefs.get("cache_dir").map(|s| s.trim()).unwrap_or("");
    if !custom.is_empty() {
        return PathBuf::from(custom);
    }
    local_app_data().join("sanjake").join("cache")
}

fn read_console(path: &Path) -> String {
    let text = ini::read_text_or_empty(path);
    let first = ini::strip_bom(text.lines().next().unwrap_or("")).trim().to_ascii_lowercase();
    if first == "s" {
        "s".into()
    } else {
        "x".into()
    }
}

fn read_game_dir(root: &Path) -> String {
    let text = ini::read_text_or_empty(&root.join("game-dir.txt"));
    let first = ini::strip_bom(text.lines().next().unwrap_or("")).trim().trim_matches('"').to_string();
    first
}

fn load_prefs(root: &Path) -> BTreeMap<String, String> {
    let raw = ini::parse_prefs(&ini::read_text_or_empty(&root.join("launcher-ui.ini")));
    let mut prefs = default_prefs();
    for (k, v) in raw {
        if prefs.contains_key(&k) {
            prefs.insert(k, v);
        }
    }
    prefs
}

fn make_paths(root: &Path, game_dir: &str, prefs: &BTreeMap<String, String>) -> Paths {
    let data_dir = resolve_data_root(prefs);
    let cache_dir = resolve_cache_root(prefs);
    let settings_file = data_dir.join("7952987A").join("settings.ini");
    Paths {
        root: root.display().to_string(),
        game_dir: game_dir.to_string(),
        data_dir: data_dir.display().to_string(),
        cache_dir: cache_dir.display().to_string(),
        settings_file: settings_file.display().to_string(),
        options_file: root.join("options.ini").display().to_string(),
        bindings_file: root.join("bindings.ini").display().to_string(),
        launcher_ini: root.join("launcher.ini").display().to_string(),
        prefs_file: root.join("launcher-ui.ini").display().to_string(),
        logs_dir: root.join("logs").display().to_string(),
        mods_dir: root.join("mods").display().to_string(),
        backups_dir: root.join("backups").display().to_string(),
        shader_replace_dir: root.join("bin").join("shader-replace").display().to_string(),
    }
}

fn game_exe_state(game_dir: &str) -> (String, u64) {
    let trimmed = game_dir.trim();
    if trimmed.is_empty() {
        return ("missing".into(), 0);
    }
    let exe = Path::new(trimmed).join("game_scarlett_master.exe");
    match fs::metadata(&exe) {
        Ok(m) if m.is_file() => {
            if m.len() == 0 {
                ("empty".into(), 0)
            } else {
                ("ok".into(), m.len())
            }
        }
        _ => ("missing".into(), 0),
    }
}

fn make_status(root: &Path, game_dir: &str, prefs: &BTreeMap<String, String>) -> Status {
    let bin = root.join("bin");
    let (state, bytes) = game_exe_state(game_dir);
    let shader_count = fs::read_dir(root.join("bin").join("shader-replace"))
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.path().extension().is_some_and(|x| x.eq_ignore_ascii_case("dxil")))
                .count()
        })
        .unwrap_or(0);
    let cache_dir = resolve_cache_root(prefs);
    let data_dir = resolve_data_root(prefs);
    Status {
        game_exe_state: state,
        game_exe_bytes: bytes,
        sanjake_exe: bin.join("sanjake.exe").is_file(),
        agility: bin.join("D3D12").join("D3D12Core.dll").is_file(),
        fsr: bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll").is_file(),
        dlss: bin.join("dlss").join("nvngx_dlss.dll").is_file(),
        dlss_rr: bin.join("dlss").join("nvngx_dlssd.dll").is_file(),
        xess: bin.join("xess").join("libxess_fg.dll").is_file() && bin.join("xess").join("libxell.dll").is_file(),
        sdl: bin.join("SDL3.dll").is_file() || bin.join("sdl").join("SDL3.dll").is_file(),
        streamline: bin.join("streamline").join("sl.interposer.dll").is_file(),
        shader_count,
        benchmark_ready: root.join("scripts").join("run-rx6650xt-auto.ps1").is_file(),
        cache_exists: cache_dir.is_dir(),
        settings_exists: data_dir.join("7952987A").join("settings.ini").is_file(),
        benchmark_history: tools::benchmark_history(root),
    }
}

fn bootstrap_inner(launcher: &Launcher) -> Bootstrap {
    let root = &launcher.root;
    let defs = defs::load_settings_defs(root);
    let (engine_defs, store_packs) = defs::load_engine_defs(root);
    let runtime_defs = defs::runtime_defs();
    let prefs = load_prefs(root);
    let game_dir = read_game_dir(root);
    let console = read_console(&root.join("launcher.ini"));
    let options = ini::parse_options(&ini::read_text_or_empty(&root.join("options.ini")));
    let settings_path = resolve_data_root(&prefs).join("7952987A").join("settings.ini");
    let settings = ini::parse_settings(&ini::read_text_or_empty(&settings_path));
    let bindings = ini::parse_bindings(&ini::read_text_or_empty(&root.join("bindings.ini")));
    let hardware = launcher.hardware();
    let paths = make_paths(root, &game_dir, &prefs);
    let status = make_status(root, &game_dir, &prefs);
    let mods = tools::list_mods(root);
    Bootstrap {
        root: root.display().to_string(),
        game_dir,
        console,
        options,
        settings,
        bindings,
        prefs,
        hardware,
        settings_defs: defs,
        engine_defs,
        runtime_defs,
        store_packs,
        binding_names: BINDING_NAMES.to_vec(),
        paths,
        status,
        mods,
    }
}

fn normalize_prefs(mut prefs: BTreeMap<String, String>, root: &Path) -> Result<BTreeMap<String, String>, String> {
    for (k, v) in prefs.clone() {
        match k.as_str() {
            "close_on_play" | "memory_check" | "save_backup" | "quality_ultra" => {
                let lv = v.trim().to_ascii_lowercase();
                if lv != "on" && lv != "off" {
                    return Err(format!("{k}: use on ou off"));
                }
                prefs.insert(k, lv);
            }
            "extra" => {
                let norm = defs::normalize_extra_entries(&v)?;
                prefs.insert(k, norm);
            }
            "data_dir" | "cache_dir" => {
                let trimmed = v.trim().to_string();
                if trimmed.contains('\n') || trimmed.contains('\r') {
                    return Err(format!("{k}: caminho inválido"));
                }
                if !trimmed.is_empty() {
                    let b = root.display().to_string().replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
                    let q = trimmed.replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
                    if q == b || q.starts_with(&format!("{b}\\")) {
                        return Err(format!("{k}: a pasta precisa ficar fora da pasta do sanjake"));
                    }
                }
                prefs.insert(k, trimmed);
            }
            _ => {}
        }
    }
    Ok(prefs)
}

#[tauri::command]
fn bootstrap(launcher: State<'_, Launcher>) -> Bootstrap {
    bootstrap_inner(&launcher)
}

#[tauri::command]
fn save_all(launcher: State<'_, Launcher>, payload: SavePayload) -> Result<Bootstrap, String> {
    let root = &launcher.root;
    let (engine_defs, store_packs) = defs::load_engine_defs(root);
    let runtime_defs = defs::runtime_defs();
    let settings_defs = defs::load_settings_defs(root);

    let mut options = payload.options.clone();
    // O launcher não expõe "extra"/"data_dir"/"cache_dir" em options.ini: vivem nas preferências.
    options.remove("extra");
    options.remove("data_dir");
    options.remove("cache_dir");
    // Offline store: mantém o formato antigo (IDs em maiúsculas, sem repetição).
    let options = defs::validate_options(&options, &engine_defs, &runtime_defs, &store_packs)?;

    ini::validate_bindings(&payload.bindings)?;
    let prefs = normalize_prefs(payload.prefs.clone(), root)?;
    let console = if payload.console.trim().eq_ignore_ascii_case("s") { "s" } else { "x" };
    let game_dir = payload.game_dir.trim().trim_matches('"').to_string();

    let experimental_keys: std::collections::BTreeSet<String> = settings_defs
        .iter()
        .filter(|d| d.experimental)
        .map(|d| d.key.clone())
        .collect();

    for (k, v) in &payload.settings {
        if v.contains('\n') || v.contains('\r') || k.contains('\n') || k.contains('\r') {
            return Err(format!("{k}: valor inválido"));
        }
    }

    let write = |res: std::io::Result<()>, what: &str| -> Result<(), String> {
        res.map_err(|e| format!("Não foi possível gravar {what}: {e}"))
    };

    write(fs::create_dir_all(root), "a pasta do launcher")?;
    write(fs::write(root.join("game-dir.txt"), format!("{game_dir}\r\n")), "game-dir.txt")?;
    write(ini::write_options(&root.join("options.ini"), &options), "options.ini")?;
    write(ini::write_prefs(&root.join("launcher-ui.ini"), &prefs), "launcher-ui.ini")?;
    write(fs::write(root.join("launcher.ini"), format!("{console}\r\n")), "launcher.ini")?;
    let write_empty = root.join("bindings.ini").exists();
    write(ini::write_bindings(&root.join("bindings.ini"), &payload.bindings, write_empty), "bindings.ini")?;

    let data_dir = resolve_data_root(&prefs);
    let settings_path = data_dir.join("7952987A").join("settings.ini");
    write(
        ini::write_settings(&settings_path, &payload.settings, defs::CORE_SETTINGS, |k| experimental_keys.contains(k)),
        "settings.ini",
    )?;

    Ok(bootstrap_inner(&launcher))
}

#[tauri::command]
fn profile_changes(launcher: State<'_, Launcher>, name: String) -> Result<ChangeSet, String> {
    let hw = launcher.hardware();
    profiles::profile_changes(&hw, &name, &launcher.root)
}

#[tauri::command]
fn recommendation_changes(launcher: State<'_, Launcher>) -> ChangeSet {
    profiles::recommendation_changes(&launcher.hardware())
}

fn read_console_or_x(root: &Path) -> String {
    let c = read_console(&root.join("launcher.ini"));
    if c == "s" { "s".into() } else { "x".into() }
}

#[tauri::command]
fn launch(launcher: State<'_, Launcher>, mode: String) -> Result<String, String> {
    let root = &launcher.root;
    if tools::game_running() {
        return Err("O SANJAKE já está em execução.".into());
    }
    let game_dir = read_game_dir(root);
    let exe = Path::new(game_dir.trim()).join("game_scarlett_master.exe");
    if game_dir.trim().is_empty() || !exe.is_file() {
        return Err("Escolha a pasta do jogo com game_scarlett_master.exe antes de jogar.".into());
    }
    let prefs = load_prefs(root);
    if prefs.get("save_backup").map(|s| s.as_str()) == Some("on") {
        let data_dir = resolve_data_root(&prefs);
        let _ = tools::backup_saves(&data_dir, root);
    }
    if mode == "benchmark" {
        let script = root.join("scripts").join("run-rx6650xt-auto.ps1");
        if !script.is_file() {
            return Err("scripts\\run-rx6650xt-auto.ps1 não encontrado.".into());
        }
        let tag = format!("sanjake-{}", util::stamp_now());
        util::hidden_command("powershell.exe")
            .current_dir(root)
            .args([
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
                &script.display().to_string(),
                "-Tag",
                &tag,
                "-CardTimes",
                "-NoCapture",
            ])
            .spawn()
            .map_err(|e| format!("Não foi possível iniciar o benchmark: {e}"))?;
        return Ok("Benchmark Series S iniciado (90 s no mundo, CardTimes, sem capturas).".into());
    }
    let script = root.join("bin").join("launch.ps1");
    if !script.is_file() {
        return Err("bin\\launch.ps1 não encontrado.".into());
    }
    let console = read_console_or_x(root);
    let mut cmd = util::hidden_command("powershell.exe");
    cmd.current_dir(root);
    cmd.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", &script.display().to_string()]);
    if console == "s" {
        cmd.arg("-SeriesS");
    }
    cmd.spawn().map_err(|e| format!("Não foi possível iniciar o jogo: {e}"))?;
    Ok("Jogo iniciado. Acompanhe em logs\\play.log.".into())
}

fn open_kind(root: &Path, kind: &str) -> Result<String, String> {
    let prefs = load_prefs(root);
    let data_dir = resolve_data_root(&prefs);
    let cache_dir = resolve_cache_root(&prefs);
    let game_dir = read_game_dir(root);
    let path: PathBuf = match kind {
        "logs" => root.join("logs"),
        "data" => data_dir,
        "cache" => cache_dir,
        "mods" => root.join("mods"),
        "saves" => data_dir.join("7952987A").join("saves"),
        "game" => PathBuf::from(game_dir),
        "root" => root.to_path_buf(),
        "shaders" => root.join("bin").join("shader-replace"),
        "backups" => root.join("backups"),
        "settings" => data_dir.join("7952987A"),
        _ => return Err(format!("Pasta desconhecida: {kind}")),
    };
    fs::create_dir_all(&path).ok();
    tools::open_folder(&path)?;
    Ok(path.display().to_string())
}

#[tauri::command]
fn open_folder(launcher: State<'_, Launcher>, kind: String) -> Result<String, String> {
    open_kind(&launcher.root, &kind)
}

#[tauri::command]
fn export_logs_zip(launcher: State<'_, Launcher>) -> Result<String, String> {
    let prefs = load_prefs(&launcher.root);
    let data_dir = resolve_data_root(&prefs);
    let path = tools::export_logs_zip(&launcher.root, &data_dir)?;
    let _ = tools::reveal_file(&path);
    Ok(path.display().to_string())
}

#[tauri::command]
fn change_data_dir(launcher: State<'_, Launcher>, picked: Option<String>) -> Result<DataDirChange, String> {
    if tools::game_running() {
        return Err("Feche o jogo antes de trocar a pasta dos saves.".into());
    }
    let root = &launcher.root;
    let prefs = load_prefs(root);
    let from = resolve_data_root(&prefs);
    let default = local_app_data().join("sanjake").join("data");
    let to = match picked.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        None => default.clone(),
        Some(raw) => {
            if raw.contains('\n') || raw.contains('\r') {
                return Err("Caminho inválido.".into());
            }
            tools::data_of(Path::new(raw.trim_matches('"')))
        }
    };
    let (new_saves, newest) = tools::saves_in(&to);
    let newest_ms = newest
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64);
    let current_pref = prefs.get("data_dir").cloned().unwrap_or_default();
    if to == from {
        return Ok(DataDirChange {
            pref: current_pref,
            data_dir: from.display().to_string(),
            previous: from.display().to_string(),
            changed: false,
            new_saves,
            old_saves: new_saves,
            newest_ms,
        });
    }
    if tools::nested(&from, &to) {
        return Err("A nova pasta dos saves não pode ficar dentro da atual, nem a atual dentro dela.".into());
    }
    let b = root.display().to_string().replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
    let q = to.display().to_string().replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
    if q == b || q.starts_with(&format!("{b}\\")) {
        return Err("A pasta dos saves precisa ficar fora da pasta do SANJAKE.".into());
    }
    let pref = if to == default { String::new() } else { to.display().to_string().trim_end_matches(['\\', '/']).to_string() };
    let (old_saves, _) = tools::saves_in(&from);
    Ok(DataDirChange {
        pref,
        data_dir: to.display().to_string(),
        previous: from.display().to_string(),
        changed: true,
        new_saves,
        old_saves,
        newest_ms,
    })
}

#[tauri::command]
fn copy_data(launcher: State<'_, Launcher>, from: String, to: String) -> Result<(), String> {
    if tools::game_running() {
        return Err("Feche o jogo antes de copiar os saves.".into());
    }
    let from = PathBuf::from(from.trim());
    let to = PathBuf::from(to.trim());
    if from.as_os_str().is_empty() || to.as_os_str().is_empty() || tools::nested(&from, &to) {
        return Err("Pastas inválidas para copiar os saves.".into());
    }
    let b = launcher.root.display().to_string().replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
    let q = to.display().to_string().replace('/', "\\").trim_end_matches('\\').to_ascii_lowercase();
    if q == b || q.starts_with(&format!("{b}\\")) {
        return Err("A pasta dos saves precisa ficar fora da pasta do SANJAKE.".into());
    }
    tools::copy_data(&from, &to)
}

#[tauri::command]
fn game_running() -> bool {
    tools::game_running()
}

#[tauri::command]
fn end_game() -> Result<(), String> {
    tools::end_game()
}

#[tauri::command]
fn measure_cache(launcher: State<'_, Launcher>) -> u64 {
    let prefs = load_prefs(&launcher.root);
    tools::cache_size(&resolve_cache_root(&prefs))
}

#[tauri::command]
fn clear_cache(launcher: State<'_, Launcher>) -> Result<String, String> {
    if tools::game_running() {
        return Err("Feche o jogo antes de limpar o cache.".into());
    }
    let prefs = load_prefs(&launcher.root);
    let dir = resolve_cache_root(&prefs);
    tools::clear_cache(&dir)?;
    Ok(dir.display().to_string())
}

#[tauri::command]
async fn install_xess(launcher: State<'_, Launcher>) -> Result<String, String> {
    let root = launcher.root.clone();
    tauri::async_runtime::spawn_blocking(move || deps::install_xess(&root))
        .await
        .map_err(|e| format!("Falha ao baixar o Intel XeSS: {e}"))??;
    Ok("Intel XeSS instalado em bin\\xess.".into())
}

#[tauri::command]
fn list_mods(launcher: State<'_, Launcher>) -> Vec<ModInfo> {
    tools::list_mods(&launcher.root)
}

#[tauri::command]
fn toggle_mod(launcher: State<'_, Launcher>, name: String, on: bool) -> Result<Vec<ModInfo>, String> {
    if tools::game_running() {
        return Err("Feche o jogo antes de alterar mods.".into());
    }
    tools::toggle_mod(&launcher.root, &name, on)?;
    Ok(tools::list_mods(&launcher.root))
}

fn main() {
    let root = find_root();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .manage(Launcher { root, hardware: Mutex::new(None) })
        .invoke_handler(tauri::generate_handler![
            bootstrap,
            save_all,
            profile_changes,
            recommendation_changes,
            launch,
            open_folder,
            export_logs_zip,
            change_data_dir,
            copy_data,
            game_running,
            end_game,
            measure_cache,
            clear_cache,
            install_xess,
            list_mods,
            toggle_mod
        ])
        .run(tauri::generate_context!())
        .expect("error while running SANJAKE");
}
