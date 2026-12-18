//! Intel XeSS frame generation DLLs, from Intel's own SDK release, each checked against its
//! SHA-256 and Intel's Authenticode signature before it is put in `bin\xess` (what
//! `bin\launch.ps1`'s `Get-Xess` does at launch, now with a signature check and without
//! PowerShell's downloader).
//!
//! Uses only Windows' own means: https downloads with WinHTTP (the system's proxy settings),
//! SHA-256 with CNG, the signer of an Authenticode signature with WinTrust, and zip archives
//! with the system's `tar.exe`.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::Serialize;
use windows_sys::Win32::Networking::WinHttp::*;

const XESS_URL: &str = "https://github.com/intel/xess/releases/download/v3.0.2/XeSS_SDK_3.0.2.zip";
const XESS_SHA: &str = "88B8A373F30E33F3558A77A93E634F11B8132FC3047EA1A8EDEEAD32B8471990";
const XESS_FILES: [(&str, &str); 2] = [
    ("libxess_fg.dll", "EC5E0C65E075570C6EDE72618BB666D0BE0C2E10B2EA9762C0FE8CB8E375AB27"),
    ("libxell.dll", "D2030DCD694FDA8F2EC7E044B13E6DB8F0B56D4BA9113A5EFAD334E3F3DED8C7"),
];
const XESS_SIGNER: &str = "Intel Corporation";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_path(p: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    p.as_os_str().encode_wide().chain(std::iter::once(0)).collect()
}

/// A WinHTTP handle, closed when dropped.
struct Handle(*mut core::ffi::c_void);

impl Drop for Handle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: a handle WinHTTP gave, closed once.
            unsafe { WinHttpCloseHandle(self.0) };
        }
    }
}

/// A failure of WinHTTP itself (its codes 12001-12192).
#[derive(Debug)]
struct NetError {
    what: String,
    code: i32,
}

impl std::fmt::Display for NetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self.code {
            12002 => "o servidor demorou demais para responder",
            12007 => "não foi possível resolver o nome do servidor (DNS)",
            12029 => "não foi possível conectar ao servidor",
            12030 => "a conexão com o servidor foi encerrada",
            12152 => "não foi possível ler a resposta do servidor",
            12157 | 12175 => "não foi possível fazer a conexão segura",
            _ => "erro do WinHTTP",
        };
        write!(f, "{} falhou (WinHTTP {}: {text})", self.what, self.code)
    }
}

impl std::error::Error for NetError {}

fn last_error(what: &str) -> anyhow::Error {
    let e = std::io::Error::last_os_error();
    match e.raw_os_error() {
        Some(code @ 12001..=12192) => anyhow::Error::new(NetError { what: what.to_owned(), code }),
        _ => anyhow::anyhow!("{what} falhou ({e})"),
    }
}

/// The host, port and path (with the query) of an `https` address.
fn split(url: &str) -> Result<(String, u16, String)> {
    let rest = url.strip_prefix("https://").context("apenas endereços https são baixados")?;
    let (authority, path) = match rest.find('/') {
        Some(at) => (&rest[..at], &rest[at..]),
        None => (rest, "/"),
    };
    if authority.is_empty() || authority.contains('@') {
        bail!("endereço sem host: {url}");
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => (h, p.parse::<u16>().with_context(|| format!("porta de {url}"))?),
        None => (authority, INTERNET_DEFAULT_HTTPS_PORT),
    };
    Ok((host.to_owned(), port, path.to_owned()))
}

/// A request sent and answered: its status, and the handles that keep it.
struct Answer {
    _session: Handle,
    _connection: Handle,
    request: Handle,
    status: u32,
}

fn ask(url: &str, verb: &str, follow: bool) -> Result<Answer> {
    ask_with_headers(url, verb, follow, None)
}

fn ask_with_headers(url: &str, verb: &str, follow: bool, headers: Option<&str>) -> Result<Answer> {
    let (host, port, path) = split(url)?;
    let agent = wide(concat!("SANJAKE/", env!("CARGO_PKG_VERSION")));
    // SAFETY: terminated strings that outlive each call; handles kept in `Handle`s.
    unsafe {
        let session = Handle(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, std::ptr::null(), std::ptr::null(), 0));
        if session.0.is_null() {
            return Err(last_error("WinHttpOpen"));
        }
        let host_w = wide(&host);
        let connection = Handle(WinHttpConnect(session.0, host_w.as_ptr(), port, 0));
        if connection.0.is_null() {
            return Err(last_error("WinHttpConnect"));
        }
        let (verb_w, path_w) = (wide(verb), wide(&path));
        let request = Handle(WinHttpOpenRequest(
            connection.0,
            verb_w.as_ptr(),
            path_w.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        ));
        if request.0.is_null() {
            return Err(last_error("WinHttpOpenRequest"));
        }
        if !follow {
            let never: u32 = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
            WinHttpSetOption(request.0, WINHTTP_OPTION_REDIRECT_POLICY, (&raw const never).cast(), size_of::<u32>() as u32);
        }
        let headers_w: Vec<u16> = headers.map(|h| h.encode_utf16().chain(std::iter::once(0)).collect()).unwrap_or_default();
        let (headers_ptr, headers_len) = match headers {
            Some(_) => (headers_w.as_ptr(), headers_w.len().saturating_sub(1) as u32),
            None => (std::ptr::null(), 0),
        };
        if WinHttpSendRequest(request.0, headers_ptr, headers_len, std::ptr::null(), 0, 0, 0) == 0 {
            return Err(last_error(&format!("a requisição a {host}")));
        }
        if WinHttpReceiveResponse(request.0, std::ptr::null_mut()) == 0 {
            return Err(last_error(&format!("a resposta de {host}")));
        }
        let status = number_header(&request, WINHTTP_QUERY_STATUS_CODE).unwrap_or(0);
        Ok(Answer { _session: session, _connection: connection, request, status })
    }
}

fn read_body(answer: &Answer, url: &str) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let mut read = 0u32;
        // SAFETY: a request answered; a buffer of its length.
        if unsafe { WinHttpReadData(answer.request.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut read) } == 0 {
            return Err(last_error(&format!("lendo {url}")));
        }
        if read == 0 {
            break;
        }
        out.extend_from_slice(&buf[..read as usize]);
    }
    Ok(out)
}

fn get_text(url: &str, headers: &str) -> Result<String> {
    let headers = (!headers.is_empty()).then_some(headers);
    let answer = ask_with_headers(url, "GET", true, headers)?;
    if answer.status != 200 {
        bail!("{url} respondeu {}", answer.status);
    }
    String::from_utf8(read_body(&answer, url)?).context("resposta não é UTF-8")
}

pub(crate) fn fetch_text(url: &str) -> Result<String> {
    get_text(url, "")
}

pub(crate) fn github_text(url: &str) -> Result<String> {
    let headers = format!(
        "User-Agent: SANJAKE/{}\r\nAccept: application/vnd.github+json\r\n",
        env!("CARGO_PKG_VERSION")
    );
    get_text(url, &headers)
}

fn number_header(request: &Handle, which: u32) -> Option<u32> {
    let mut value = 0u32;
    let mut size = size_of::<u32>() as u32;
    // SAFETY: a request answered; a u32 of its size.
    let ok = unsafe {
        WinHttpQueryHeaders(request.0, which | WINHTTP_QUERY_FLAG_NUMBER, std::ptr::null(), (&raw mut value).cast(), &mut size, std::ptr::null_mut())
    } != 0;
    ok.then_some(value)
}

/// `url` into `out` (made as `<out>.part`, renamed when complete).
pub(crate) fn download(url: &str, out: &Path) -> Result<()> {
    let answer = ask(url, "GET", true)?;
    if answer.status != 200 {
        bail!("{url} respondeu {}", answer.status);
    }
    let part = out.with_extension("part");
    let mut file = std::io::BufWriter::new(std::fs::File::create(&part).with_context(|| format!("criando {}", part.display()))?);
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let mut read = 0u32;
        // SAFETY: a request answered; a buffer of its length.
        if unsafe { WinHttpReadData(answer.request.0, buf.as_mut_ptr().cast(), buf.len() as u32, &mut read) } == 0 {
            drop(file);
            let _ = std::fs::remove_file(&part);
            return Err(last_error(&format!("lendo {url}")));
        }
        if read == 0 {
            break;
        }
        file.write_all(&buf[..read as usize])?;
    }
    file.flush()?;
    drop(file);
    std::fs::rename(&part, out).with_context(|| format!("renomeando {} para {}", part.display(), out.display()))?;
    Ok(())
}

/// The SHA-256 of `path`, as 64 upper-case hex digits.
pub(crate) fn sha256_file(path: &Path) -> Result<String> {
    use windows_sys::Win32::Security::Cryptography::{
        BCRYPT_HASH_HANDLE, BCRYPT_SHA256_ALG_HANDLE, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash, BCryptHashData,
    };
    let mut file = std::fs::File::open(path).with_context(|| format!("abrindo {}", path.display()))?;
    let mut hash: BCRYPT_HASH_HANDLE = std::ptr::null_mut();
    // SAFETY: the system's SHA-256 pseudo-handle; the object is the provider's own.
    if unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &mut hash, std::ptr::null_mut(), 0, std::ptr::null(), 0, 0) } != 0 {
        bail!("BCryptCreateHash falhou");
    }
    let mut buf = vec![0u8; 1 << 16];
    let result = (|| -> Result<[u8; 32]> {
        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            // SAFETY: a hash made above; `n` bytes of the buffer.
            if unsafe { BCryptHashData(hash, buf.as_ptr(), n as u32, 0) } != 0 {
                bail!("BCryptHashData falhou");
            }
        }
        let mut digest = [0u8; 32];
        // SAFETY: a hash made above; 32 bytes for SHA-256.
        if unsafe { BCryptFinishHash(hash, digest.as_mut_ptr(), 32, 0) } != 0 {
            bail!("BCryptFinishHash falhou");
        }
        Ok(digest)
    })();
    // SAFETY: the hash made above, destroyed once.
    unsafe { BCryptDestroyHash(hash) };
    Ok(result?.iter().map(|b| format!("{b:02X}")).collect())
}

fn has_sha(path: &Path, sha: &str) -> bool {
    path.is_file() && sha256_file(path).is_ok_and(|s| s == sha)
}

/// The subject of the certificate that signed `path` (`CN=..., O=..., C=...`), if its
/// Authenticode signature is valid; an error otherwise.
fn signer(path: &Path) -> Result<String> {
    use windows_sys::Win32::Security::Cryptography::{CERT_NAME_RDN_TYPE, CERT_X500_NAME_STR, CertGetNameStringW};
    use windows_sys::Win32::Security::WinTrust::*;
    let file = wide_path(path);
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
        pcwszFilePath: file.as_ptr(),
        hFile: std::ptr::null_mut(),
        pgKnownSubject: std::ptr::null_mut(),
    };
    let mut data = WINTRUST_DATA {
        cbStruct: size_of::<WINTRUST_DATA>() as u32,
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 { pFile: &mut info },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL | WTD_REVOCATION_CHECK_NONE,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: filled structures that live through the calls below.
    let code = unsafe { WinVerifyTrust(std::ptr::null_mut(), &mut action, (&raw mut data).cast()) };
    let subject = (code == 0).then(|| {
        // SAFETY: the state the verification left open; the signer's chain it holds.
        unsafe {
            let prov = WTHelperProvDataFromStateData(data.hWVTStateData);
            if prov.is_null() {
                return None;
            }
            let sgnr = WTHelperGetProvSignerFromChain(prov, 0, 0, 0);
            if sgnr.is_null() || (*sgnr).csCertChain == 0 || (*sgnr).pasCertChain.is_null() {
                return None;
            }
            let cert = (*(*sgnr).pasCertChain).pCert;
            if cert.is_null() {
                return None;
            }
            let kind: u32 = CERT_X500_NAME_STR;
            let mut buf = vec![0u16; 1024];
            let n = CertGetNameStringW(cert, CERT_NAME_RDN_TYPE, 0, (&raw const kind).cast(), buf.as_mut_ptr(), buf.len() as u32);
            (n > 1).then(|| String::from_utf16_lossy(&buf[..n as usize - 1]))
        }
    });
    data.dwStateAction = WTD_STATEACTION_CLOSE;
    // SAFETY: as above; closes the state the first call opened.
    unsafe { WinVerifyTrust(std::ptr::null_mut(), &mut action, (&raw mut data).cast()) };
    if code != 0 {
        bail!("{} não tem assinatura válida ({:#x})", path.display(), code as u32);
    }
    subject.flatten().with_context(|| format!("sem assinante em {}", path.display()))
}

fn signed_by(path: &Path, who: &str) -> bool {
    signer(path).is_ok_and(|s| s.contains(who))
}

fn tar_exe() -> PathBuf {
    std::env::var_os("SystemRoot")
        .map_or_else(|| PathBuf::from("C:\\Windows"), PathBuf::from)
        .join("System32")
        .join("tar.exe")
}

/// The members of `archive` into `dir` with the system's `tar.exe`; its window hidden.
pub(crate) fn unzip(archive: &Path, dir: &Path, members: &[String]) -> Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::fs::create_dir_all(dir).with_context(|| format!("criando {}", dir.display()))?;
    let tar = tar_exe();
    let output = std::process::Command::new(&tar)
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(dir)
        .args(members)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .with_context(|| format!("executando {}", tar.display()))?;
    if !output.status.success() {
        bail!("tar não extraiu {} ({}): {}", archive.display(), output.status, String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(())
}

pub(crate) fn archive_members(archive: &Path) -> Result<Vec<String>> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let tar = tar_exe();
    let output = std::process::Command::new(&tar)
        .arg("-tf")
        .arg(archive)
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .with_context(|| format!("executando {}", tar.display()))?;
    if !output.status.success() {
        bail!("tar não listou {} ({}): {}", archive.display(), output.status, String::from_utf8_lossy(&output.stderr).trim());
    }
    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .map(|l| l.trim().trim_end_matches('/').to_string())
        .filter(|l| !l.is_empty())
        .collect())
}

/// Installs XeSS into `<root>\bin\xess`; an already installed pair is kept.
pub fn install_xess(root: &Path) -> Result<(), String> {
    let dir = root.join("bin").join("xess");
    let temp = std::env::temp_dir().join(format!("sanjake-xess-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);
    let result = install_xess_in(&dir, &temp);
    let _ = std::fs::remove_dir_all(&temp);
    result.map_err(|e| format!("Não foi possível baixar o Intel XeSS: {e:#}"))
}

fn install_xess_in(dir: &Path, temp: &Path) -> Result<()> {
    std::fs::create_dir_all(dir).with_context(|| format!("criando {}", dir.display()))?;
    if XESS_FILES.iter().all(|(n, sha)| has_sha(&dir.join(n), sha)) {
        return Ok(());
    }
    std::fs::create_dir_all(temp).with_context(|| format!("criando {}", temp.display()))?;
    let pkg = temp.join("XeSS_SDK_3.0.2.zip");
    download(XESS_URL, &pkg)?;
    let got = sha256_file(&pkg)?;
    if got != XESS_SHA {
        let _ = std::fs::remove_file(&pkg);
        bail!("o SHA-256 do download é {got}, não {XESS_SHA}; nada foi instalado");
    }
    let x = temp.join("x");
    let _ = std::fs::remove_dir_all(&x);
    let mut members: Vec<String> = XESS_FILES.iter().map(|(n, _)| format!("bin/{n}")).collect();
    members.push("LICENSE.txt".to_owned());
    unzip(&pkg, &x, &members)?;
    for (n, sha) in XESS_FILES {
        let from = x.join("bin").join(n);
        if !from.is_file() {
            bail!("{n} não está no pacote");
        }
        let to = dir.join(n);
        std::fs::copy(&from, &to).with_context(|| format!("copiando {n}"))?;
        if !has_sha(&to, sha) || !signed_by(&to, XESS_SIGNER) {
            let _ = std::fs::remove_file(&to);
            bail!("{n} falhou na conferência de SHA-256 ou de assinatura");
        }
    }
    // Intel's terms go with its files (its license asks for them with a redistribution).
    let _ = std::fs::copy(x.join("LICENSE.txt"), dir.join("LICENSE-XeSS.txt"));
    Ok(())
}

// ── FSR 4.1 modificado (INT8) ────────────────────────────────────────────────
// O mesmo catálogo que o OptiScaler Client usa: builds INT8 modificados do FSR 4
// (zgauthier2000/cyboman) publicados em Optiscaler-Client/OptiScaler-Extras.
const FSR_MOD_REPO: &str = "Optiscaler-Client/OptiScaler-Extras";
const FSR_MOD_DLL: &str = "amd_fidelityfx_upscaler_dx12.dll";

#[derive(Debug, Clone, PartialEq)]
struct FsrModRelease {
    tag: String,
    name: String,
    asset_name: String,
    url: String,
    sha256: String,
    size: u64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct FsrModChoice {
    pub tag: String,
    pub name: String,
    pub asset: String,
    pub size_mb: f64,
    pub recommended: bool,
}

/// `4.1.2` de uma tag como `FSR_4.1.2_RX6000_Exact` ou `FSR_4.1.1b`.
fn fsr_tag_version(tag: &str) -> Option<(u32, u32, u32)> {
    for part in tag.split('_') {
        let digits: String = part.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect();
        if !digits.contains('.') {
            continue;
        }
        let mut it = digits.split('.').map(|p| p.parse::<u32>().ok());
        let (Some(a), Some(b), Some(c)) = (it.next().flatten(), it.next().flatten(), it.next().flatten()) else { continue };
        return Some((a, b, c));
    }
    None
}

fn fsr_tag_arch(tag: &str) -> Option<u32> {
    let t = tag.to_ascii_uppercase();
    if t.contains("RX6000") {
        Some(6000)
    } else if t.contains("RX7000") {
        Some(7000)
    } else {
        None
    }
}

fn gpu_fsr_arch(gpu: &str) -> Option<u32> {
    let g = gpu.to_ascii_uppercase();
    if g.contains("RX 6000") || g.contains("RX 6") || g.contains("RX6") || g.contains("RDNA2") || g.contains("RDNA 2") {
        Some(6000)
    } else if g.contains("RX 7000") || g.contains("RX 7") || g.contains("RX7") || g.contains("RDNA3") || g.contains("RDNA 3") {
        Some(7000)
    } else {
        None
    }
}

fn parse_fsr_mod_releases(json: &str) -> Vec<FsrModRelease> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let Some(list) = value.as_array() else { return Vec::new() };
    let mut out = Vec::new();
    for rel in list {
        let Some(tag) = rel.get("tag_name").and_then(|v| v.as_str()) else { continue };
        let tag = tag.trim().trim_start_matches(['v', 'V']);
        if fsr_tag_version(tag).is_none() {
            continue;
        }
        let name = rel.get("name").and_then(|v| v.as_str()).unwrap_or(tag).trim().to_string();
        let Some(asset) = rel.get("assets").and_then(|v| v.as_array()).and_then(|assets| {
            assets.iter().find(|a| {
                let n = a.get("name").and_then(|v| v.as_str()).unwrap_or("").to_ascii_lowercase();
                (n.ends_with(".zip") || n.ends_with(".7z")) && a.get("browser_download_url").and_then(|v| v.as_str()).is_some()
            })
        }) else {
            continue;
        };
        let asset_name = asset.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let url = asset.get("browser_download_url").and_then(|v| v.as_str()).unwrap_or("").to_string();
        let digest = asset.get("digest").and_then(|v| v.as_str()).unwrap_or("").to_ascii_lowercase();
        let Some(sha256) = digest.strip_prefix("sha256:") else { continue };
        if sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            continue;
        }
        out.push(FsrModRelease {
            tag: tag.to_string(),
            name,
            asset_name,
            url,
            sha256: sha256.to_ascii_uppercase(),
            size: asset.get("size").and_then(|v| v.as_u64()).unwrap_or(0),
        });
    }
    out
}

type FsrModRank = ((u32, u32, u32), u8, u8, u8, std::cmp::Reverse<usize>);

/// Candidato preferido: maior versão; arquitetura da GPU (RX 6000/RX 7000;
/// RX 7000 quando desconhecida); `Exact` (mesma imagem da AMD); sem `Lite`;
/// ordem da API do GitHub no empate.
fn fsr_mod_rank(r: &FsrModRelease, wanted: Option<u32>, index: usize) -> FsrModRank {
    let version = fsr_tag_version(&r.tag).unwrap_or((0, 0, 0));
    let arch = fsr_tag_arch(&r.tag);
    let arch_score = match (wanted, arch) {
        (Some(w), Some(a)) if w == a => 3,
        (Some(_), _) => 0,
        (None, Some(7000)) => 2,
        (None, Some(6000)) => 1,
        (None, _) => 0,
    };
    let t = r.tag.to_ascii_lowercase();
    let exact = u8::from(t.contains("exact") && !t.contains("lossy"));
    let non_lite = u8::from(!t.contains("lite"));
    (version, arch_score, exact, non_lite, std::cmp::Reverse(index))
}

fn pick_fsr_mod_release(json: &str, gpu: &str) -> Option<FsrModRelease> {
    let wanted = gpu_fsr_arch(gpu);
    parse_fsr_mod_releases(json)
        .into_iter()
        .enumerate()
        .filter_map(|(i, r)| fsr_tag_version(&r.tag).map(|_| (r, i)))
        .max_by_key(|(r, i)| fsr_mod_rank(r, wanted, *i))
        .map(|(r, _)| r)
}

fn release_by_tag(json: &str, tag: &str) -> Option<FsrModRelease> {
    let tag = tag.trim();
    parse_fsr_mod_releases(json).into_iter().find(|r| r.tag.eq_ignore_ascii_case(tag))
}

fn fsr_mod_api_json() -> Result<String> {
    let api = format!("https://api.github.com/repos/{FSR_MOD_REPO}/releases?per_page=30");
    github_text(&api)
}

fn fsr_mod_choices(json: &str, gpu: &str) -> Vec<FsrModChoice> {
    let wanted = gpu_fsr_arch(gpu);
    let mut releases: Vec<(FsrModRelease, usize)> = parse_fsr_mod_releases(json)
        .into_iter()
        .filter(|r| fsr_tag_version(&r.tag).is_some())
        .enumerate()
        .map(|(i, r)| (r, i))
        .collect();
    releases.sort_by_key(|(r, i)| std::cmp::Reverse(fsr_mod_rank(r, wanted, *i)));
    let recommended = releases.first().map(|(r, _)| r.tag.clone());
    releases
        .into_iter()
        .map(|(r, _)| FsrModChoice {
            recommended: recommended.as_deref() == Some(r.tag.as_str()),
            tag: r.tag,
            name: r.name,
            asset: r.asset_name,
            size_mb: ((r.size as f64 / 1_048_576.0) * 10.0).round() / 10.0,
        })
        .collect()
}

/// Todas as versões modificadas publicadas no repositório Extras, da mais nova
/// para a mais antiga, com a recomendada para a GPU marcada.
pub fn list_fsr_modified(gpu: &str) -> Result<Vec<FsrModChoice>, String> {
    let json = fsr_mod_api_json().map_err(|e| format!("Não foi possível consultar as versões do FSR modificado: {e:#}"))?;
    Ok(fsr_mod_choices(&json, gpu))
}

fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_file(&p, name) {
                return Some(f);
            }
        } else if p.file_name().is_some_and(|n| n.to_string_lossy().eq_ignore_ascii_case(name)) {
            return Some(p);
        }
    }
    None
}

/// Baixa a versão escolhida (ou a mais nova compatível com a GPU, se `tag` for
/// `None`) do FSR 4.1 modificado (INT8, OptiScaler Extras) e a instala em
/// `<root>\bin\fsr-modified` junto do loader e da geração de quadros de `bin\fsr`.
/// Devolve a tag da release instalada.
pub fn install_fsr_modified(root: &Path, gpu: &str, tag: Option<&str>) -> Result<String, String> {
    let base = root.join("bin").join("fsr");
    if !base.join("amd_fidelityfx_loader_dx12.dll").is_file() {
        return Err("Não foi possível baixar o FSR modificado: bin\\fsr\\amd_fidelityfx_loader_dx12.dll não existe.".into());
    }
    let temp = std::env::temp_dir().join(format!("sanjake-fsr-mod-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&temp);
    let result = install_fsr_modified_in(root, gpu, tag, &temp);
    let _ = std::fs::remove_dir_all(&temp);
    result.map_err(|e| format!("Não foi possível baixar o FSR modificado: {e:#}"))
}

fn install_fsr_modified_in(root: &Path, gpu: &str, tag: Option<&str>, temp: &Path) -> Result<String> {
    let json = fsr_mod_api_json()?;
    let release = match tag.map(str::trim).filter(|t| !t.is_empty()) {
        Some(tag) => release_by_tag(&json, tag).with_context(|| format!("a versão {tag} não está mais disponível no repositório"))?,
        None => pick_fsr_mod_release(&json, gpu).context("nenhuma release modificada encontrada no repositório")?,
    };
    std::fs::create_dir_all(temp).with_context(|| format!("criando {}", temp.display()))?;
    let archive = temp.join(&release.asset_name);
    download(&release.url, &archive)?;
    let got = sha256_file(&archive)?;
    if !got.eq_ignore_ascii_case(&release.sha256) {
        bail!("o SHA-256 do download é {got}, não {}; nada foi instalado", release.sha256);
    }
    let extracted = temp.join("x");
    let _ = std::fs::remove_dir_all(&extracted);
    // Só os arquivos esperados, nunca um caminho com `..` ou absoluto vindo do zip.
    let members: Vec<String> = archive_members(&archive)?
        .into_iter()
        .filter(|m| {
            let base = m.rsplit(['/', '\\']).next().unwrap_or(m);
            (base.eq_ignore_ascii_case(FSR_MOD_DLL) || base.eq_ignore_ascii_case("NOTICE.md"))
                && !m.starts_with('/')
                && !m.starts_with('\\')
                && !m.split(['/', '\\']).any(|p| p == "..")
        })
        .collect();
    if members.is_empty() {
        bail!("o pacote não contém amd_fidelityfx_upscaler_dx12.dll");
    }
    unzip(&archive, &extracted, &members)?;
    let upscaler = find_file(&extracted, FSR_MOD_DLL).context("o pacote não contém amd_fidelityfx_upscaler_dx12.dll")?;
    let head = std::fs::read(&upscaler).with_context(|| format!("abrindo {}", upscaler.display()))?;
    if head.len() < 2 || &head[..2] != b"MZ" {
        bail!("o arquivo baixado não é uma DLL do Windows");
    }
    let bin = root.join("bin");
    let stage = bin.join(format!("fsr-modified.stage-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&stage);
    std::fs::create_dir_all(&stage).with_context(|| format!("criando {}", stage.display()))?;
    std::fs::copy(&upscaler, stage.join(FSR_MOD_DLL))?;
    std::fs::copy(
        bin.join("fsr").join("amd_fidelityfx_loader_dx12.dll"),
        stage.join("amd_fidelityfx_loader_dx12.dll"),
    )?;
    let fg = bin.join("fsr").join("amd_fidelityfx_framegeneration_dx12.dll");
    if fg.is_file() {
        std::fs::copy(&fg, stage.join("amd_fidelityfx_framegeneration_dx12.dll"))?;
    }
    if let Some(notice) = find_file(&extracted, "NOTICE.md") {
        let _ = std::fs::copy(notice, stage.join("NOTICE-FSR4-Mod.txt"));
    }
    std::fs::write(
        stage.join("version.txt"),
        format!("{}\n{}\n{}\n", release.tag, release.name, release.asset_name),
    )?;
    let target = bin.join("fsr-modified");
    let old = bin.join(format!("fsr-modified.old-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&old);
    if target.is_dir() {
        std::fs::rename(&target, &old).with_context(|| format!("substituindo {}", target.display()))?;
    }
    if let Err(e) = std::fs::rename(&stage, &target) {
        if old.is_dir() {
            let _ = std::fs::rename(&old, &target);
        }
        let _ = std::fs::remove_dir_all(&stage);
        return Err(e).with_context(|| format!("instalando {}", target.display()));
    }
    let _ = std::fs::remove_dir_all(&old);
    Ok(release.tag)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_https_addresses_with_a_host_are_taken() {
        assert_eq!(split("https://github.com/a/b?x=1").unwrap(), ("github.com".into(), 443, "/a/b?x=1".into()));
        assert_eq!(split("https://example.org:8443").unwrap(), ("example.org".into(), 8443, "/".into()));
        assert!(split("http://github.com/a").is_err());
        assert!(split("https:///a").is_err());
        assert!(split("https://user@host/a").is_err());
    }

    #[test]
    fn sha256_of_a_known_text() {
        let dir = std::env::temp_dir().join(format!("sanjake-deps-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("abc.txt");
        std::fs::write(&f, b"abc").unwrap();
        assert_eq!(sha256_file(&f).unwrap(), "BA7816BF8F01CFEA414140DE5DAE2223B00361A396177A9CB410FF61F20015AD");
        let _ = std::fs::remove_dir_all(&dir);
    }

    const SAMPLE_RELEASES: &str = r#"[
        {"tag_name":"FSR_4.1.2_RX7000_Exact","name":"FSR 4.1.2 (Exact) - RX7000 - INT 8","assets":[{"name":"FSR4_INT8_4.1.2_RX7000_Exact.zip","browser_download_url":"https://example.test/rx7000.zip","digest":"sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"}]},
        {"tag_name":"FSR_4.1.2_RX6000_Exact","name":"FSR 4.1.2 (Exact) - RX6000 - INT 8","assets":[{"name":"FSR4_INT8_4.1.2_RX6000_Exact.zip","browser_download_url":"https://example.test/rx6000.zip","digest":"sha256:bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"}]},
        {"tag_name":"FSR_4.1.2_Lite_RX7000_Lossy","name":"FSR 4.1.2 Lite (Lossy) - RX7000 - INT 8","assets":[{"name":"FSR4_INT8_4.1.2_Lite_RX7000_Lossy.zip","browser_download_url":"https://example.test/lite-lossy.zip","digest":"sha256:cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"}]},
        {"tag_name":"FSR_4.1.1b","name":"FSR 4.1.1b - INT 8","assets":[{"name":"FSR4_INT8_4.1.1b.7z","browser_download_url":"https://example.test/411b.7z","digest":"sha256:dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd"}]},
        {"tag_name":"FSR_4.1.9_NoDigest","name":"sem hash","assets":[{"name":"x.zip","browser_download_url":"https://example.test/x.zip"}]}
    ]"#;

    #[test]
    fn fsr_mod_pick_follows_gpu_and_prefers_exact() {
        assert_eq!(pick_fsr_mod_release(SAMPLE_RELEASES, "AMD Radeon RX 6650 XT").unwrap().asset_name, "FSR4_INT8_4.1.2_RX6000_Exact.zip");
        assert_eq!(pick_fsr_mod_release(SAMPLE_RELEASES, "AMD Radeon RX 7900 XTX").unwrap().asset_name, "FSR4_INT8_4.1.2_RX7000_Exact.zip");
        assert_eq!(pick_fsr_mod_release(SAMPLE_RELEASES, "AMD Radeon RX 9070 XT").unwrap().asset_name, "FSR4_INT8_4.1.2_RX7000_Exact.zip");
        assert_eq!(fsr_tag_version("FSR_4.1.1b"), Some((4, 1, 1)));
        assert_eq!(fsr_tag_version("FSR_4.0.2c"), Some((4, 0, 2)));
        assert!(parse_fsr_mod_releases(SAMPLE_RELEASES).iter().all(|r| r.tag != "FSR_4.1.9_NoDigest"));
    }

    #[test]
    fn fsr_mod_list_offers_every_release_and_marks_gpu_pick() {
        let choices = fsr_mod_choices(SAMPLE_RELEASES, "AMD Radeon RX 6650 XT");
        assert_eq!(choices.len(), 4);
        assert_eq!(choices.iter().filter(|c| c.recommended).count(), 1);
        let rec = choices.iter().find(|c| c.recommended).unwrap();
        assert_eq!(rec.tag, "FSR_4.1.2_RX6000_Exact");
        assert_eq!(choices.last().unwrap().tag, "FSR_4.1.1b");
        assert!(release_by_tag(SAMPLE_RELEASES, "fsr_4.1.2_lite_rx7000_lossy").is_some());
    }

    #[test]
    #[ignore]
    fn fsr_mod_network_install_check() {
        let root = std::env::temp_dir().join(format!("sanjake-fsr-mod-e2e-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let fsr = root.join("bin").join("fsr");
        std::fs::create_dir_all(&fsr).unwrap();
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
        std::fs::copy(repo.join("bin").join("fsr").join("amd_fidelityfx_loader_dx12.dll"), fsr.join("amd_fidelityfx_loader_dx12.dll")).unwrap();
        let list = list_fsr_modified("AMD Radeon RX 6650 XT").unwrap();
        println!("{} versions; first: {} (recommended={})", list.len(), list[0].tag, list[0].recommended);
        assert!(list.iter().any(|c| c.tag == "FSR_4.1.2_RX7000_Exact"));
        let tag = install_fsr_modified(&root, "AMD Radeon RX 6650 XT", Some("FSR_4.1.2_RX6000_Exact")).unwrap();
        println!("installed {tag}");
        assert_eq!(tag, "FSR_4.1.2_RX6000_Exact");
        assert!(root.join("bin").join("fsr-modified").join("amd_fidelityfx_upscaler_dx12.dll").is_file());
        assert!(root.join("bin").join("fsr-modified").join("version.txt").is_file());
        let _ = std::fs::remove_dir_all(&root);
    }
}
