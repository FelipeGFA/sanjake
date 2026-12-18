//! One tracing setup for every binary.
//!
//! Filter with `SANJAKE_LOG` (falls back to `RUST_LOG`), e.g.
//! `SANJAKE_LOG=sanjake_loader=trace,info`. A plain release build logs info
//! and above whatever the filter asks for; a build with the `diagnostics`
//! feature can log every level and by default logs the layer's own debug
//! lines too.
//!
//! # Levels
//!
//! - `error`: something failed and has consequences the layer cannot
//!   cover (the device is removed, a call with no fallback fails).
//! - `warn`: something went wrong or is not supported and the layer fell
//!   back in a way that may show (a feature refused, a file missing, a view
//!   left null). Once per kind, with a count if it repeats; never for an
//!   expected event.
//! - `info`, what a release build shows: what is running (build, console,
//!   title, device, the settings and switches in effect, the upscaler),
//!   milestones (the world is running, the title exited), and the periodic
//!   frame line with the presents' timing. A few dozen lines at the start,
//!   then a few lines each report.
//! - `debug`, what a diagnostics build shows: the periodic reports of
//!   counters, once-per-kind notes, the debugging switches' states, and
//!   events that come at most a few hundred times a run.
//! - `trace`: one line per object, call or frame beyond that; shown only
//!   when `SANJAKE_LOG` asks for it.
//!
//! # Form
//!
//! - A message starts with its subject and a colon (`copy queue: ...`,
//!   `pipelines: ...`): the thing it is about, in plain words, not the
//!   module, which the target already names.
//! - Then what happened, in plain words. A report says what it counts and
//!   over what (`per frame`, `since the last line`).
//! - Every number has a label and a unit (`sent 12.3 MB/frame`,
//!   `waited 0.4 ms`); identifiers are fields (`hash=...`).
//! - No history and no commentary: no "as before", run names, or why the
//!   code is as it is. That is for comments.
//! - A count that shows a wrong premise when it is not 0 says `expected 0`.
//! - A long report continues on lines indented two spaces; no line much
//!   past 200 characters.

use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::util::SubscriberInitExt;

/// The most verbose level this build can log.
const CAP: LevelFilter = if cfg!(feature = "diagnostics") {
    LevelFilter::TRACE
} else {
    LevelFilter::INFO
};

/// The filter without `SANJAKE_LOG`: info, and in a diagnostics build the
/// debug lines of the layer's own crates (every target starting `sanjake`).
const DEFAULT: &str = if cfg!(feature = "diagnostics") {
    "info,sanjake=debug"
} else {
    "info"
};

use std::io::Write;
use std::sync::OnceLock;
use std::sync::mpsc::{SyncSender, sync_channel};

struct AsyncStderr {
    tx: SyncSender<Vec<u8>>,
    buf: Vec<u8>,
}

impl Write for AsyncStderr {
    fn write(&mut self, data: &[u8]) -> std::io::Result<usize> {
        self.buf.extend_from_slice(data);
        Ok(data.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        if !self.buf.is_empty() {
            let chunk = std::mem::take(&mut self.buf);
            let _ = self.tx.try_send(chunk);
        }
        Ok(())
    }
}

impl Drop for AsyncStderr {
    fn drop(&mut self) {
        let _ = self.flush();
    }
}

fn async_stderr_tx() -> &'static SyncSender<Vec<u8>> {
    static TX: OnceLock<SyncSender<Vec<u8>>> = OnceLock::new();
    TX.get_or_init(|| {
        let (tx, rx) = sync_channel::<Vec<u8>>(4096);
        let _ = std::thread::Builder::new()
            .name("sanjake-log".into())
            .spawn(move || {
                let stderr = std::io::stderr();
                let mut handle = std::io::BufWriter::with_capacity(64 * 1024, stderr.lock());
                while let Ok(chunk) = rx.recv() {
                    let _ = handle.write_all(&chunk);
                    while let Ok(more) = rx.try_recv() {
                        let _ = handle.write_all(&more);
                    }
                    let _ = handle.flush();
                }
            });
        tx
    })
}

pub fn init() {
    let filter = std::env::var("SANJAKE_LOG")
        .or_else(|_| std::env::var("RUST_LOG"))
        .ok()
        .and_then(|v| EnvFilter::try_new(v).ok())
        .unwrap_or_else(|| EnvFilter::new(DEFAULT));
    let tx = async_stderr_tx().clone();
    let _ = tracing_subscriber::registry()
        .with(CAP)
        .with(filter)
        .with(
            tracing_subscriber::fmt::layer()
                .with_target(true)
                .with_writer(move || AsyncStderr { tx: tx.clone(), buf: Vec::with_capacity(256) }),
        )
        .try_init();
}
