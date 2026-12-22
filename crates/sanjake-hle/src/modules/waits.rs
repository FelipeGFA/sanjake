//! The title's `Sleep`, passed to the host with the call's place in the
//! title noted for the frame's waits (`sanjake_gpu::framewaits`): its
//! polls sleep where its render thread ends a frame and where one of its
//! pools has run out, and only the place tells those apart.
#![allow(non_snake_case)]

use crate::{HleModule, hle_export, runtime};

/// `Sleep(ms)`: the return address is the place, and it is on the stack
/// only here, before any frame of ours.
#[unsafe(naked)]
extern "system" fn Sleep(_ms: u32) {
    core::arch::naked_asm!("mov rdx, [rsp]", "jmp {from}", from = sym sleep_from)
}

fn skip_render_yield() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        !std::env::var("SANJAKE_SKIP_RENDER_YIELD")
            .ok()
            .is_some_and(|v| ["0", "off", "false", "no"].iter().any(|s| v.trim().eq_ignore_ascii_case(s)))
    })
}

/// `Sleep(ms)` called from `caller`.
extern "system" fn sleep_from(ms: u32, caller: usize) {
    // An offset past the image's end is a caller above the title, and
    // reads as one.
    let place = runtime::main_image().and_then(|base| caller.checked_sub(base)).unwrap_or(0);
    if ms == 0 && place == 0x986b03 && skip_render_yield() {
        return;
    }
    // SAFETY: plain wait.
    sanjake_gpu::framewaits::title_sleep(place, ms, || unsafe { windows_sys::Win32::System::Threading::Sleep(ms) });
}

pub(crate) fn module() -> HleModule {
    HleModule {
        name: "waits",
        dlls: &["kernel32.dll", "kernelbase.dll", "api-ms-win-core-synch-*"],
        exports: vec![hle_export!(Sleep)],
    }
}
