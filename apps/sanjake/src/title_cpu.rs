//! Three recording-thread optimizations to the title's own processor code
//! (ported from Clancy 2.0, build 1.0.2.1 only), each behind its own switch
//! (`=0` turns each off). Every site is verified byte-for-byte against the
//! mapped executable before patching and safely skipped if anything differs.
//!
//! - [`cas`] (`SANJAKE_TITLE_CAS_ADD`): 44 contested `lock cmpxchg` loops on
//!   the graphics context counter become one `lock xadd` each.
//! - [`scan`] (`SANJAKE_TITLE_FAST_SCAN`): the sweep of the context's 17,984
//!   bytes of slots scans 128 bytes at a time with AVX2 (scalar fallback if
//!   AVX2 is absent).
//! - [`pso`] (`SANJAKE_TITLE_PSO_CACHE`): lock-free thread-local cache in
//!   front of the title's global-lock pipeline lookup (`+0xB5A5D0`), invalidated
//!   by an epoch counter across teardowns (verified across 33.75M lookups in
//!   Clancy 2.0 with 0 mismatches).

mod cas;
mod pso;
mod ring;
mod scan;

/// BLAKE3 of build 1.0.2.1's image, the only build the offsets describe.
const RETAIL_BUILD: &str = "b99f876b74d4a77f03af5f878223b27bd647b5c35a79d5decd9f716504239e93";

/// Whether the bytes at `rva` of the image at `base` equal `expected`.
///
/// # Safety
/// The image of build 1.0.2.1 is mapped at `base`.
unsafe fn holds(base: usize, rva: usize, expected: &[u8]) -> bool {
    // SAFETY: inside the mapped image, by contract (the offsets are its own).
    unsafe { std::slice::from_raw_parts((base + rva) as *const u8, expected.len()) == expected }
}

/// Installs the enabled title-CPU patches in the image at `base` (build
/// 1.0.2.1 only). Call before the title runs, after other hooks.
pub fn install(blake3_hex: &str, base: usize) {
    let cas = sanjake_core::switch::on_by_default(cas::SWITCH);
    let scan = sanjake_core::switch::on_by_default(scan::SWITCH);
    let ring = sanjake_core::switch::on_by_default(ring::SWITCH);
    let pso_mode = pso::mode();
    let pso = pso_mode.is_some();
    if !(cas || scan || ring || pso) {
        return;
    }
    if blake3_hex != RETAIL_BUILD {
        tracing::info!(
            "title cpu: none for this build (SANJAKE_TITLE_CAS_ADD, SANJAKE_TITLE_FAST_SCAN, SANJAKE_TITLE_JOB_RING, SANJAKE_TITLE_PSO_CACHE)"
        );
        return;
    }
    if cas {
        // SAFETY: the retail image (its hash), mapped at `base`; no title code runs yet.
        match unsafe { cas::install(base) } {
            Ok(n) => tracing::info!(
                "title cpu: {n} loops of the graphics context's count are one locked add each ({})",
                cas::SWITCH
            ),
            Err(e) => tracing::warn!("title cpu: the context's count left as it is: {e} ({})", cas::SWITCH),
        }
    }
    if scan {
        // SAFETY: as above.
        match unsafe { scan::install(base) } {
            Ok(()) => tracing::info!(
                "title cpu: the context's slots are swept 128 bytes at a time with AVX2 (title+{:#x}, {})",
                scan::AT,
                scan::SWITCH
            ),
            Err(e) => tracing::warn!("title cpu: the context's sweep left as it is: {e} ({})", scan::SWITCH),
        }
    }
    if ring {
        // SAFETY: as above.
        match unsafe { ring::install(base) } {
            Ok(()) => tracing::info!(
                "title cpu: the job-dependency ring's divisions are compare-wrap stubs ({})",
                ring::SWITCH
            ),
            Err(e) => tracing::warn!("title cpu: the job-dependency ring left as it is: {e} ({})", ring::SWITCH),
        }
    }
    if pso {
        let verify = pso_mode == Some(pso::Mode::Verify);
        // SAFETY: as above.
        match unsafe { pso::install(base, verify) } {
            Ok(()) if verify => tracing::info!(
                "title cpu: each thread keeps the pipeline objects the title's lookup gave it, checked against the lookup's every time and counted every {} s; the lookup's are given ({}=verify)",
                pso::REPORT_EVERY.as_secs(),
                pso::SWITCH
            ),
            Ok(()) => tracing::info!(
                "title cpu: each thread keeps the pipeline objects the title's lookup gave it until the title tears its table down ({}=1)",
                pso::SWITCH
            ),
            Err(e) => tracing::warn!("title cpu: the pipeline lookup left as it is: {e} ({})", pso::SWITCH),
        }
    }
}
