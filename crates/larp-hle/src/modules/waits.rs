//! The title's `Sleep`, passed to the host with the call's place in the
//! title noted for the frame's waits (`larp_gpu::framewaits`): its
//! polls sleep where its render thread ends a frame and where one of its
//! pools has run out, and only the place tells those apart.
#![allow(non_snake_case)]

use std::cell::Cell;
use std::time::{Duration, Instant};

use crate::{HleModule, hle_export, runtime};

/// Gap beyond which consecutive `Sleep(0)` calls on the same thread are no
/// longer treated as one tight spin loop.
const SLEEP0_GAP: Duration = Duration::from_micros(50);

thread_local! {
    /// Per-thread `(consecutive_burst, last_sleep0_time)` for adaptive
    /// `Sleep(0)` spin-backoff.
    static SLEEP0_BURST: Cell<(u32, Option<Instant>)> = const { Cell::new((0, None)) };
}

/// Adaptive `Sleep`: tight `Sleep(0)` loops pause briefly in user space
/// (`4x spin_loop`) for the first 15 consecutive calls and yield to the OS on
/// every 16th call (`burst & 15 == 0`) so other threads are never starved.
#[inline]
fn host_sleep(ms: u32) {
    if ms > 0 {
        SLEEP0_BURST.set((0, None));
        // SAFETY: plain wait.
        unsafe { windows_sys::Win32::System::Threading::Sleep(ms) };
        return;
    }
    // Keep the native scheduler yield unless explicitly testing the spin backoff.
    static SPIN: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*SPIN.get_or_init(|| std::env::var_os("LARP_SLEEP0_SPIN").is_some_and(|v| v == "1")) {
        // SAFETY: plain yield.
        unsafe { windows_sys::Win32::System::Threading::Sleep(0) };
        return;
    }
    let now = Instant::now();
    let (prev_burst, prev_at) = SLEEP0_BURST.get();
    let burst = match prev_at {
        Some(at) if now.duration_since(at) <= SLEEP0_GAP => prev_burst.wrapping_add(1),
        _ => 1,
    };
    SLEEP0_BURST.set((burst, Some(now)));
    if burst & 15 != 0 {
        for _ in 0..4 {
            core::hint::spin_loop();
        }
    } else {
        // SAFETY: cooperative yield to avoid starving sibling threads.
        unsafe { windows_sys::Win32::System::Threading::Sleep(0) };
    }
}

/// `Sleep(ms)`: the return address is the place, and it is on the stack
/// only here, before any frame of ours.
#[unsafe(naked)]
extern "system" fn Sleep(_ms: u32) {
    core::arch::naked_asm!("mov rdx, [rsp]", "jmp {from}", from = sym sleep_from)
}

/// `Sleep(ms)` called from `caller`.
extern "system" fn sleep_from(ms: u32, caller: usize) {
    // An offset past the image's end is a caller above the title, and
    // reads as one.
    let place = runtime::main_image().and_then(|base| caller.checked_sub(base)).unwrap_or(0);
    larp_gpu::framewaits::title_sleep(place, ms, || host_sleep(ms));
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "waits",
        dlls: &["kernel32.dll", "kernelbase.dll", "api-ms-win-core-synch-*"],
        exports: vec![hle_export!(Sleep)],
    }
}
