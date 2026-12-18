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
        if WinHttpSendRequest(request.0, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0 {
            return Err(last_error(&format!("a requisição a {host}")));
        }
        if WinHttpReceiveResponse(request.0, std::ptr::null_mut()) == 0 {
            return Err(last_error(&format!("a resposta de {host}")));
        }
        let status = number_header(&request, WINHTTP_QUERY_STATUS_CODE).unwrap_or(0);
        Ok(Answer { _session: session, _connection: connection, request, status })
    }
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
fn download(url: &str, out: &Path) -> Result<()> {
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
fn sha256_file(path: &Path) -> Result<String> {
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

/// The members of `archive` into `dir` with the system's `tar.exe`; its window hidden.
fn unzip(archive: &Path, dir: &Path, members: &[String]) -> Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    std::fs::create_dir_all(dir).with_context(|| format!("criando {}", dir.display()))?;
    let system = std::env::var_os("SystemRoot").map_or_else(|| PathBuf::from("C:\\Windows"), PathBuf::from);
    let tar = system.join("System32").join("tar.exe");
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

}
