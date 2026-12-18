//! Atualizações: procura a release mais nova no GitHub, baixa o zip do Windows, confere o
//! SHA-256 publicado e instala por cima da pasta de release (saves, configurações, cache e DLLs
//! baixadas ficam). Portado do clancy-larp.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;

const REPO_URL: &str = "https://github.com/FelipeGFA/sanjake";
const RELEASE_API: &str = "https://api.github.com/repos/FelipeGFA/sanjake/releases/latest";
const RELEASES_API: &str = "https://api.github.com/repos/FelipeGFA/sanjake/releases?per_page=30";
const RELEASE_DOWNLOAD: &str = "https://github.com/FelipeGFA/sanjake/releases/download";
const LAUNCHER_EXE: &str = "SANJAKE.exe";
const WEBVIEW_LOADER: &str = "WebView2Loader.dll";

/// `v1.5.6` ou `1.5.6` como números.
pub fn version_of(text: &str) -> Option<(u32, u32, u32)> {
    let t = text.trim().trim_start_matches(['v', 'V']);
    let mut p = t.split('.');
    let a = p.next()?.parse().ok()?;
    let b = p.next()?.parse().ok()?;
    let c = p.next()?.parse().ok()?;
    p.next().is_none().then_some((a, b, c))
}

/// A ordem de uma versão: números e, depois, um teste (`-test.N`) antes da release da mesma base.
pub fn order_of(text: &str) -> Option<(u32, u32, u32, u32)> {
    let t = text.trim().trim_start_matches(['v', 'V']);
    let (base, suffix) = match t.split_once('-') {
        Some((b, s)) => (b, Some(s)),
        None => (t, None),
    };
    let (a, b, c) = version_of(base)?;
    // Tag com data (v2026.12.06) não é versão.
    if a >= 100 {
        return None;
    }
    let n = match suffix {
        None => u32::MAX,
        Some(s) => s.strip_prefix("test.")?.parse().ok()?,
    };
    Some((a, b, c, n))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub tag: String,
    pub order: (u32, u32, u32, u32),
}

impl Release {
    /// A versão como a tag a nomeia, sem o `v` (`1.7.0-test.1`).
    pub fn version_text(&self) -> String {
        self.tag.trim_start_matches(['v', 'V']).to_owned()
    }

    pub fn is_test(&self) -> bool {
        self.order.3 != u32::MAX
    }

    pub fn zip_name(&self) -> String {
        format!("SANJAKE-{}-windows.zip", self.tag)
    }

    pub fn zip_url(&self) -> String {
        format!("{RELEASE_DOWNLOAD}/{}/{}", self.tag, self.zip_name())
    }

    pub fn sha_url(&self) -> String {
        format!("{}.sha256", self.zip_url())
    }

    pub fn notes_url(&self) -> String {
        format!("{REPO_URL}/releases/tag/{}", self.tag)
    }
}

pub fn release_of_tag(tag: &str) -> Option<Release> {
    let tag = tag.trim();
    let order = order_of(tag)?;
    Some(Release { tag: tag.to_owned(), order })
}

fn tags_in_json(json: &str) -> Result<Vec<String>> {
    let value: serde_json::Value = serde_json::from_str(json).context("resposta do GitHub inválida")?;
    Ok(value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|r| r.get("tag_name").and_then(|t| t.as_str()))
        .map(str::to_owned)
        .collect())
}

fn tag_from_json(json: &str) -> Result<Option<String>> {
    let value: serde_json::Value = serde_json::from_str(json).context("resposta do GitHub inválida")?;
    Ok(value.get("tag_name").and_then(|t| t.as_str()).map(str::to_owned))
}

/// A release estável mais nova (o GitHub exclui pré-releases e rascunhos).
pub fn latest() -> Result<Option<Release>> {
    let json = crate::deps::github_text(RELEASE_API)?;
    Ok(tag_from_json(&json)?.and_then(|tag| release_of_tag(&tag)))
}

/// A mais nova entre as últimas 30 releases, incluindo versões de teste (`-test.N`).
pub fn latest_with_tests() -> Result<Option<Release>> {
    let json = crate::deps::github_text(RELEASES_API)?;
    let tags = tags_in_json(&json)?;
    Ok(tags.iter().filter_map(|t| release_of_tag(t)).max_by_key(|r| r.order))
}

fn read_version_text(path: &Path) -> Option<String> {
    let text = crate::ini::read_text_or_empty(path);
    let line = text.lines().map(str::trim).find(|l| !l.is_empty())?;
    let v = line.trim_start_matches(['v', 'V']).trim();
    order_of(v).is_some().then(|| v.to_owned())
}

fn read_build_text(path: &Path) -> Option<String> {
    let text = crate::ini::read_text_or_empty(path);
    let line = text.lines().map(str::trim).find(|l| l.to_ascii_uppercase().starts_with("SANJAKE "))?;
    let token = line.split_whitespace().nth(1)?;
    let v = token.trim_start_matches(['v', 'V']);
    order_of(v).is_some().then(|| v.to_owned())
}

/// A versão gravada numa pasta (arquivo `VERSION` ou `BUILD.txt`), se houver.
fn folder_version(dir: &Path) -> Option<String> {
    read_version_text(&dir.join("VERSION")).or_else(|| read_build_text(&dir.join("BUILD.txt")))
}

/// A versão instalada: `VERSION`/`BUILD.txt` da pasta ou, sem eles, a versão compilada.
pub fn installed_version(root: &Path) -> String {
    folder_version(root)
        .or_else(|| {
            let v = env!("CARGO_PKG_VERSION").to_owned();
            order_of(&v).is_some().then_some(v)
        })
        .unwrap_or_else(|| "0.0.0".into())
}

/// Pasta de release (tem `bin\sanjake.exe` e não é o repositório de código-fonte).
pub fn is_packaged(root: &Path) -> bool {
    root.join("bin").join("sanjake.exe").is_file()
        && !root.join(".git").exists()
        && !root.join(".sanjake-root").is_file()
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateInfo {
    pub packaged: bool,
    pub current_version: String,
    pub latest_version: Option<String>,
    pub latest_tag: Option<String>,
    pub update_available: bool,
    pub is_test: bool,
    pub notes_url: Option<String>,
}

/// Procura a versão mais nova (consulta o GitHub também em pasta de código-fonte; só a
/// instalação exige uma pasta de release).
pub fn check(root: &Path, allow_tests: bool) -> Result<UpdateInfo> {
    let current = installed_version(root);
    let packaged = is_packaged(root);
    let release = if allow_tests { latest_with_tests()? } else { latest()? };
    Ok(match release {
        Some(r) => {
            let mine = order_of(&current);
            UpdateInfo {
                packaged,
                current_version: current,
                latest_version: Some(r.version_text()),
                latest_tag: Some(r.tag.clone()),
                update_available: mine.is_some_and(|m| r.order > m),
                is_test: r.is_test(),
                notes_url: Some(r.notes_url()),
            }
        }
        None => UpdateInfo {
            packaged,
            current_version: current,
            latest_version: None,
            latest_tag: None,
            update_available: false,
            is_test: false,
            notes_url: None,
        },
    })
}

/// `robocopy from to` com os flags dados e sem listagem; 8 ou mais é falha.
fn robocopy(from: &Path, to: &Path, flags: &[&str]) -> i32 {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::process::Command::new("robocopy")
        .arg(from)
        .arg(to)
        .args(flags)
        .args(["/NFL", "/NDL", "/NJH", "/NJS", "/NP", "/R:2", "/W:1"])
        .creation_flags(CREATE_NO_WINDOW)
        .status()
        .map_or(16, |s| s.code().unwrap_or(16))
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (std::fs::canonicalize(a), std::fs::canonicalize(b)) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

pub fn old_path(exe: &Path) -> PathBuf {
    let mut s = exe.as_os_str().to_owned();
    s.push(".old");
    PathBuf::from(s)
}

/// No início: apaga o launcher/loader antigos que uma atualização deixou renomeados.
pub fn tidy(root: &Path) {
    let _ = std::fs::remove_file(old_path(&root.join(LAUNCHER_EXE)));
    let _ = std::fs::remove_file(old_path(&root.join(WEBVIEW_LOADER)));
}

fn archive_is_safe(archive: &Path) -> Result<()> {
    for m in crate::deps::archive_members(archive)? {
        let normalized = m.replace('\\', "/");
        if normalized.starts_with('/') || normalized.split('/').any(|p| p == ".." || p.contains(':')) {
            bail!("o zip contém um caminho inválido: {m}");
        }
    }
    Ok(())
}

/// Baixa, confere pelo SHA-256 publicado, extrai e instala `tag` por cima de `root`.
/// Devolve a versão instalada (sem o `v`).
pub fn install(root: &Path, tag: &str) -> Result<String> {
    let release = release_of_tag(tag).with_context(|| format!("versão inválida: {tag}"))?;
    if !is_packaged(root) {
        bail!("esta pasta roda a partir do código-fonte; as atualizações se instalam numa pasta de release");
    }
    let version = release.version_text();
    let work = std::env::temp_dir().join(format!("sanjake-update-{version}"));
    let _ = std::fs::remove_dir_all(&work);
    std::fs::create_dir_all(&work).with_context(|| format!("criando {}", work.display()))?;
    let result = (|| -> Result<String> {
        let zip = work.join(release.zip_name());
        crate::deps::download(&release.zip_url(), &zip)?;
        let sum = crate::deps::fetch_text(&release.sha_url())?;
        let want = sum.split_whitespace().next().unwrap_or_default().to_ascii_uppercase();
        let got = crate::deps::sha256_file(&zip)?;
        if want.len() != 64 || !want.bytes().all(|b| b.is_ascii_hexdigit()) || got != want {
            bail!("SHA-256 {got}, esperado {want}");
        }
        archive_is_safe(&zip)?;
        let x = work.join("x");
        crate::deps::unzip(&zip, &x, &[])?;
        install_extracted(root, &release, &x)?;
        Ok(version)
    })();
    let _ = std::fs::remove_dir_all(&work);
    result
}

/// Confere a pasta extraída e a copia por cima de `root`: `shader-replace` espelhado (shaders
/// removidos somem) e o resto só adicionando/substituindo (saves, cache, logs e DLLs baixadas ficam).
fn install_extracted(root: &Path, release: &Release, x: &Path) -> Result<()> {
    if !x.join("bin").join("sanjake.exe").is_file() {
        bail!("o zip não é uma release do SANJAKE");
    }
    let Some(version) = folder_version(x) else {
        bail!("o zip não tem VERSION nem BUILD.txt");
    };
    if version != release.version_text() {
        bail!("a versão do zip ({version}) não é a da release ({})", release.version_text());
    }
    let shaders = x.join("bin").join("shader-replace");
    if !shaders.is_dir() {
        bail!("o zip não contém bin\\shader-replace");
    }
    let code = robocopy(&shaders, &root.join("bin").join("shader-replace"), &["/MIR"]);
    if code >= 8 {
        bail!("robocopy {code} (shader-replace)");
    }

    // Tira o executável em uso (e o WebView2Loader carregado) da frente antes de copiar.
    let mut moved_launcher = None;
    if x.join(LAUNCHER_EXE).is_file() {
        if let Ok(me) = std::env::current_exe() {
            let target = root.join(LAUNCHER_EXE);
            if same_file(&me, &target) {
                let old = old_path(&target);
                let _ = std::fs::remove_file(&old);
                std::fs::rename(&target, &old).context("renomeando o launcher em execução")?;
                moved_launcher = Some((target, old));
            }
        }
    }
    let mut moved_loader = None;
    let loader = root.join(WEBVIEW_LOADER);
    if x.join(WEBVIEW_LOADER).is_file() && loader.is_file() {
        let old = old_path(&loader);
        let _ = std::fs::remove_file(&old);
        std::fs::rename(&loader, &old).context("renomeando WebView2Loader.dll")?;
        moved_loader = Some((loader, old));
    }

    let code = robocopy(x, root, &["/E", "/XD", &shaders.display().to_string()]);
    if code >= 8 {
        for (target, old) in moved_loader.into_iter().chain(moved_launcher) {
            if !target.exists() && old.exists() {
                let _ = std::fs::rename(&old, &target);
            }
        }
        bail!("robocopy {code}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_and_tags() {
        assert_eq!(order_of("v0.1.1"), Some((0, 1, 1, u32::MAX)));
        assert_eq!(order_of("v0.2.0-test.2"), Some((0, 2, 0, 2)));
        assert!(order_of("v0.2.0-test.1") < order_of("v0.2.0"));
        assert!(order_of("v0.2.0-test.1") > order_of("v0.1.1"));
        assert_eq!(order_of("v0.2.0-beta.1"), None);
        assert_eq!(order_of("v2026.12.06"), None);
        assert_eq!(version_of("v0.1.1"), Some((0, 1, 1)));
        assert_eq!(version_of("v2026.12.06.1"), None);
        let r = release_of_tag("v0.1.2-test.1").unwrap();
        assert_eq!(r.version_text(), "0.1.2-test.1");
        assert_eq!(r.zip_name(), "SANJAKE-v0.1.2-test.1-windows.zip");
        assert_eq!(r.zip_url(), "https://github.com/FelipeGFA/sanjake/releases/download/v0.1.2-test.1/SANJAKE-v0.1.2-test.1-windows.zip");
        assert_eq!(r.sha_url(), format!("{}.sha256", r.zip_url()));
        assert_eq!(r.notes_url(), "https://github.com/FelipeGFA/sanjake/releases/tag/v0.1.2-test.1");
        assert!(r.is_test());
        assert!(!release_of_tag("v0.1.1").unwrap().is_test());
    }

    #[test]
    fn latest_with_tests_picks_highest_order() {
        let json = r#"[{"tag_name":"v0.2.0-test.1"},{"tag_name":"v0.1.1"},{"tag_name":"v0.2.0-test.2"},{"tag_name":"linux-1"}]"#;
        let tags = tags_in_json(json).unwrap();
        let best = tags.iter().filter_map(|t| release_of_tag(t)).max_by_key(|r| r.order).unwrap();
        assert_eq!(best.tag, "v0.2.0-test.2");
        let stable = tags.iter().filter_map(|t| release_of_tag(t)).filter(|r| !r.is_test()).max_by_key(|r| r.order).unwrap();
        assert_eq!(stable.tag, "v0.1.1");
    }

    #[test]
    fn installed_version_and_packaged_folder() {
        let d = std::env::temp_dir().join(format!("sanjake-update-ver-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bin")).unwrap();
        std::fs::write(d.join("bin").join("sanjake.exe"), b"x").unwrap();
        assert!(is_packaged(&d));
        std::fs::write(d.join("VERSION"), "0.2.0\n").unwrap();
        assert_eq!(installed_version(&d), "0.2.0");
        std::fs::remove_file(d.join("VERSION")).unwrap();
        std::fs::write(d.join("BUILD.txt"), "SANJAKE v0.0.1\r\ncommit: abc\r\n").unwrap();
        assert_eq!(installed_version(&d), "0.0.1");
        std::fs::write(d.join(".sanjake-root"), "").unwrap();
        assert!(!is_packaged(&d));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn install_extracted_replaces_app_files_and_keeps_user_data() {
        let base = std::env::temp_dir().join(format!("sanjake-update-copy-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let root = base.join("root");
        let x = base.join("x");
        std::fs::create_dir_all(root.join("bin").join("shader-replace")).unwrap();
        std::fs::create_dir_all(root.join("mods")).unwrap();
        std::fs::write(root.join("options.ini"), "frame_rate = 60\n").unwrap();
        std::fs::write(root.join("mods").join("foo.dll"), b"mod").unwrap();
        std::fs::write(root.join("bin").join("shader-replace").join("old.dxil"), b"old").unwrap();
        std::fs::write(root.join("bin").join("custom.dll"), b"user dll").unwrap();
        std::fs::write(root.join("SANJAKE.exe"), b"old launcher").unwrap();
        std::fs::write(root.join("WebView2Loader.dll"), b"old loader").unwrap();

        std::fs::create_dir_all(x.join("bin").join("shader-replace")).unwrap();
        std::fs::write(x.join("VERSION"), "0.1.2\n").unwrap();
        std::fs::write(x.join("SANJAKE.exe"), b"new launcher").unwrap();
        std::fs::write(x.join("WebView2Loader.dll"), b"new loader").unwrap();
        std::fs::write(x.join("bin").join("sanjake.exe"), b"new engine").unwrap();
        std::fs::write(x.join("bin").join("shader-replace").join("new.dxil"), b"new").unwrap();

        let rel = release_of_tag("v0.1.2").unwrap();
        install_extracted(&root, &rel, &x).unwrap();
        assert_eq!(std::fs::read(root.join("SANJAKE.exe")).unwrap(), b"new launcher");
        assert_eq!(std::fs::read(root.join("WebView2Loader.dll")).unwrap(), b"new loader");
        assert!(old_path(&root.join("WebView2Loader.dll")).is_file());
        assert_eq!(std::fs::read(root.join("bin").join("sanjake.exe")).unwrap(), b"new engine");
        assert!(!root.join("bin").join("shader-replace").join("old.dxil").exists());
        assert!(root.join("bin").join("shader-replace").join("new.dxil").is_file());
        assert_eq!(std::fs::read(root.join("options.ini")).unwrap(), b"frame_rate = 60\n");
        assert!(root.join("mods").join("foo.dll").is_file());
        assert!(root.join("bin").join("custom.dll").is_file());
        tidy(&root);
        assert!(!old_path(&root.join("WebView2Loader.dll")).exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    #[ignore]
    fn update_check_network() {
        let d = std::env::temp_dir().join(format!("sanjake-update-net-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bin")).unwrap();
        std::fs::write(d.join("bin").join("sanjake.exe"), b"x").unwrap();
        std::fs::write(d.join("VERSION"), "0.0.1\n").unwrap();
        let info = check(&d, false).unwrap();
        println!("update info: {:?}", info);
        assert!(info.packaged);
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    #[ignore]
    fn update_install_network() {
        let d = std::env::temp_dir().join(format!("sanjake-update-install-net-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(d.join("bin")).unwrap();
        std::fs::write(d.join("bin").join("sanjake.exe"), b"old engine").unwrap();
        std::fs::write(d.join("options.ini"), "frame_rate = 60\n").unwrap();
        let v = install(&d, "v0.0.1").unwrap();
        println!("installed {v}");
        assert_eq!(v, "0.0.1");
        assert!(d.join("SANJAKE.exe").is_file());
        assert_eq!(std::fs::metadata(d.join("bin").join("sanjake.exe")).unwrap().len() > 1000, true);
        assert_eq!(std::fs::read(d.join("options.ini")).unwrap(), b"frame_rate = 60\n");
        assert_eq!(installed_version(&d), "0.0.1");
        let _ = std::fs::remove_dir_all(&d);
    }
}
