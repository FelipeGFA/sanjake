//! Residency priorities of the card memory the layer makes.
//!
//! Past its budget, the system moves allocations of the process out of the
//! card's memory into the PC's, and the card then reads them over the bus.
//! Without a priority the system has no way to tell a render target the
//! next pass writes from a streamed texture no draw has read for a minute,
//! and it may move either. `ID3D12Device1::SetResidencyPriority` tells it
//! which to keep: the system moves allocations of lower priority first.
//!
//! What every frame reads or writes is given [`HIGH`]: the alias pool's
//! heaps (render targets and the textures of the title's passes), the
//! title's texture objects, the fed graphics heap, binding's scratch and
//! tables, and what frame generation and sharpening make. Everything else
//! (streamed textures, geometry, host copies of title memory, ray tracing)
//! keeps the default, normal. Diagnostics' memory is given low priority.
//! A priority is set once, where the object is counted
//! (`crate::hostmem::committed`, `crate::hostmem::heap`), and only for
//! objects in the card's memory: objects that own their memory (heaps and
//! committed resources), never placed resources.
//!
//! Only the order of demotion changes: nothing is made, dropped or kept
//! that would not be otherwise, and a priority changes nothing while the
//! process is within its budget. The textures D3D12 Memory Allocator places
//! (`crate::texheap`) are not counted here and keep the default.
//!
//! `LARP_RESIDENCY_PRIORITY=0` (or `off`) sets none, as before.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use crate::hostmem::{Place, Pool};

/// The priority of what every frame uses. Above it the system's
/// documentation advises against (`MAXIMUM` is not guaranteed).
pub(crate) const HIGH: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY_HIGH;
/// The priority of memory the game can do without.
const LOW: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY_LOW;

/// The priority of `pool`'s memory in the card, or `None` for the default
/// (normal, no call).
pub(crate) fn of(pool: Pool) -> Option<D3D12_RESIDENCY_PRIORITY> {
    match pool {
        Pool::AliasPool | Pool::Textures | Pool::FedHeap | Pool::Bind | Pool::FrameGen | Pool::Sharpen => Some(HIGH),
        Pool::Diagnostics => Some(LOW),
        Pool::Streamed
        | Pool::Copies
        | Pool::Geometry
        | Pool::RayTracing
        | Pool::Upload
        | Pool::ReadBack => None,
    }
}

/// Whether priorities are set (`LARP_RESIDENCY_PRIORITY`).
/// Defaults to off on Windows WDDM (avoids VidMm residency paging stalls on 8 GB cards;
/// set `LARP_RESIDENCY_PRIORITY=1` or `on` to enable).
fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = std::env::var_os("LARP_RESIDENCY_PRIORITY")
            .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("on") || v.eq_ignore_ascii_case("true"));
        tracing::info!(on, "perf: residency priorities of the card memory the frame uses (LARP_RESIDENCY_PRIORITY)");
        on
    })
}


fn flag_on(value: Option<&std::ffi::OsStr>) -> bool {
    value
        .and_then(|v| v.to_str())
        .map(str::trim)
        .is_none_or(|v| {
            v != "0"
                && !v.eq_ignore_ascii_case("off")
                && !v.eq_ignore_ascii_case("false")
                && !v.eq_ignore_ascii_case("no")
        })
}

/// Whether the shared alias pool's heaps (`crate::poolheap`, cards with a
/// budget under 10 GiB) are tagged high priority, as the committed render
/// targets and depth buffers they stand for are
/// (`LARP_RESIDENCY_ALIAS_POOL`, default on, `0` turns it off; needs
/// `LARP_RESIDENCY_PRIORITY` on).
///
/// Left at the default priority, that heap (about 0.5 GiB of every pass's
/// targets) ranks under the card buffer heaps and is what the system moves
/// to the PC's memory when a new heap needs room (#3789: a 512 MiB heap of
/// aliased placed resources moved off the card for two new 128 MiB heaps of
/// the high class, 22 failed moves back, the wait for the card at 90 to 128
/// ms a frame from then on; #4650 measured it: 25.9 fps fell to 7.7 without
/// it, 26.5 fell only to 18-20 with it).
pub(crate) fn alias_pool() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| {
        let on = on() && flag_on(std::env::var_os("LARP_RESIDENCY_ALIAS_POOL").as_deref());
        if on {
            tracing::info!(
                "residency: the shared alias pool's heaps are kept at the render targets' priority \
                 (LARP_RESIDENCY_ALIAS_POOL)"
            );
        }
        on
    })
}

/// Objects given a priority, and calls that failed.
static SET: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);

/// Gives `object` (a heap or a committed resource, just made for `pool`
/// at `place`) its pool's priority, if it has one and lies in the card.
pub(crate) fn set(object: &ID3D12Object, pool: Pool, place: Place) {
    if place != Place::Card {
        return;
    }
    let Some(priority) = of(pool) else { return };
    if !on() {
        return;
    }
    let Some(host) = crate::host::host() else { return };
    let (Ok(device), Ok(pageable)) = (host.device.cast::<ID3D12Device1>(), object.cast::<ID3D12Pageable>()) else {
        failed(pool, "no ID3D12Device1 or not a pageable object");
        return;
    };
    // SAFETY: one live pageable object of this device and its priority.
    match unsafe { device.SetResidencyPriority(1, &Some(pageable), &priority) } {
        Ok(()) => {
            if SET.fetch_add(1, Relaxed) == 0 {
                tracing::info!(
                    "residency priority: the card memory every frame uses (alias pool, texture objects, fed heap, \
                     binding, frame generation, sharpening) is kept in the card ahead of the rest when the system \
                     moves memory out (LARP_RESIDENCY_PRIORITY=0 turns it off)"
                );
            }
        }
        Err(e) => failed(pool, &e.to_string()),
    }
}

/// Gives `heap` (an `ID3D12Heap` of ours, just made) `priority` when
/// priorities are on: the shared alias pool's heaps are not committed
/// resources and take no per-texture priority, so this is the only place
/// their class is set (`crate::poolheap`, `residency::alias_pool`).
pub(crate) fn set_heap(heap: &ID3D12Heap, priority: D3D12_RESIDENCY_PRIORITY) {
    if !on() {
        return;
    }
    let Some(host) = crate::host::host() else { return };
    let (Ok(device), Ok(pageable)) = (host.device.cast::<ID3D12Device1>(), heap.cast::<ID3D12Pageable>()) else {
        failed(Pool::AliasPool, "no ID3D12Device1 or not a pageable heap");
        return;
    };
    // SAFETY: one live pageable heap of this device and its priority.
    match unsafe { device.SetResidencyPriority(1, &Some(pageable), &priority) } {
        Ok(()) => {
            SET.fetch_add(1, Relaxed);
        }
        Err(e) => failed(Pool::AliasPool, &e.to_string()),
    }
}

/// Counts a failure and says the first.
fn failed(pool: Pool, why: &str) {
    static SAID: AtomicBool = AtomicBool::new(false);
    FAILED.fetch_add(1, Relaxed);
    if !SAID.swap(true, Relaxed) {
        tracing::warn!(pool = pool.name(), why, "residency priority: not set (said once; counted)");
    }
}

/// Objects given a priority so far, and those whose call failed.
pub(crate) fn counts() -> (u64, u64) {
    (SET.load(Relaxed), FAILED.load(Relaxed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_frame_pools_are_high_and_the_rest_default() {
        for pool in crate::hostmem::POOLS {
            let want = match pool {
                Pool::AliasPool | Pool::Textures | Pool::FedHeap | Pool::Bind | Pool::FrameGen | Pool::Sharpen => {
                    Some(D3D12_RESIDENCY_PRIORITY_HIGH)
                }
                Pool::Diagnostics => Some(D3D12_RESIDENCY_PRIORITY_LOW),
                _ => None,
            };
            assert_eq!(of(pool), want, "{pool:?}");
        }
    }

    #[test]
    fn high_stays_below_maximum() {
        assert!(HIGH.0 < D3D12_RESIDENCY_PRIORITY_MAXIMUM.0);
        assert!(LOW.0 < D3D12_RESIDENCY_PRIORITY_NORMAL.0);
    }
}
