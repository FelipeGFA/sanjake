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
//! `SANJAKE_RESIDENCY_PRIORITY=0` (or `off`) sets none, as before.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::Interface;

use crate::hostmem::{Place, Pool};

/// The priority of what every frame uses. Above it the system's
/// documentation advises against (`MAXIMUM` is not guaranteed).
const HIGH: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY_HIGH;
/// The priority of memory the game can do without.
const LOW: D3D12_RESIDENCY_PRIORITY = D3D12_RESIDENCY_PRIORITY_LOW;

/// The priority of `pool`'s memory in the card, or `None` for the default
/// (normal, no call).
pub(crate) fn of(pool: Pool) -> Option<D3D12_RESIDENCY_PRIORITY> {
    match pool {
        Pool::AliasPool | Pool::Textures | Pool::FedHeap | Pool::Bind | Pool::FrameGen | Pool::Sharpen => Some(HIGH),
        Pool::Diagnostics => Some(LOW),
        Pool::Streamed
        | Pool::RayReconstruction
        | Pool::Copies
        | Pool::Geometry
        | Pool::RayTracing
        | Pool::Upload
        | Pool::ReadBack => None,
    }
}

/// Whether priorities are set (`SANJAKE_RESIDENCY_PRIORITY`).
fn on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    crate::perf_flags::env_bool(&ON, "SANJAKE_RESIDENCY_PRIORITY", "residency priorities of the card memory the frame uses")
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
                     moves memory out (SANJAKE_RESIDENCY_PRIORITY=0 turns it off)"
                );
            }
        }
        Err(e) => failed(pool, &e.to_string()),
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

// WDDM paging transfers cover the entire adapter. Only eviction bytes are process-specific.
fn paging(device: &ID3D12Device) -> Result<[u64; 5], i32> {
    use windows_sys::Wdk::Graphics::Direct3D::*;
    use windows_sys::Win32::{Foundation::LUID, System::Threading::GetCurrentProcess};
    // SAFETY: the device stays alive, both output buffers are writable and each
    // union member is read only after a successful query of its matching type.
    unsafe {
        let id = device.GetAdapterLuid();
        let mut q = D3DKMT_QUERYSTATISTICS {
            Type: D3DKMT_QUERYSTATISTICS_ADAPTER,
            AdapterLuid: LUID { LowPart: id.LowPart, HighPart: id.HighPart },
            ..Default::default()
        };
        let status = D3DKMTQueryStatistics(&raw mut q);
        if status < 0 {
            return Err(status);
        }
        let p = q.QueryResult.AdapterInformation.PagingTransfer;
        q.Type = D3DKMT_QUERYSTATISTICS_PROCESS_ADAPTER;
        q.hProcess = GetCurrentProcess();
        q.QueryResult = Default::default();
        let status = D3DKMTQueryStatistics(&raw mut q);
        if status < 0 {
            return Err(status);
        }
        let evicted = q.QueryResult.ProcessAdapterInformation.CommitmentData.TotalBytesEvictedFromProcess;
        Ok([evicted, p.BytesTransferredFromMdlToMemory, p.BytesTransferredFromMemoryToMdl,
            p.BytesTransferredFromApertureToMemory, p.BytesTransferredFromMemoryToAperture])
    }
}

pub(crate) fn paging_line() {
    let Some(host) = crate::host::host() else { return };
    if crate::host::on_wine() {
        return;
    }
    match paging(&host.device) {
        Ok([process_evicted, mdl_to_memory, memory_to_mdl, aperture_to_memory, memory_to_aperture]) =>
            tracing::info!(process_evicted, mdl_to_memory, memory_to_mdl, aperture_to_memory, memory_to_aperture,
                "WDDM cumulative bytes (transfers adapter-wide)"),
        Err(status) => tracing::warn!(status, "WDDM paging counters unavailable"),
    }
}

#[test]
#[ignore = "requires a hardware D3D12 device and WDDM"]
fn wddm_paging_probe() {
    use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
    let mut device: Option<ID3D12Device> = None;
    // SAFETY: valid output slot for the default adapter.
    unsafe { D3D12CreateDevice(None, D3D_FEATURE_LEVEL_12_0, &mut device) }.unwrap();
    let device = device.unwrap();
    println!("WDDM bytes {:?}", paging(&device).unwrap());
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
