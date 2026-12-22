//! Small host copies (`<= 192 KiB`) packed into shared `256 KiB` default heaps.
//!
//! On AMD drivers, a 64 KiB committed buffer consumes a full 256 KiB allocation.
//! When `ownedslab` declines growth under VRAM pressure, packing small copies
//! 4-per-256 KiB heap avoids the 4x allocation bloat and cuts spill to shared RAM.

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

use windows::Win32::Graphics::Direct3D12::{
    D3D12_CPU_PAGE_PROPERTY_UNKNOWN, D3D12_HEAP_DESC, D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS, D3D12_HEAP_PROPERTIES,
    D3D12_HEAP_TYPE_DEFAULT, D3D12_MEMORY_POOL_UNKNOWN, ID3D12Heap, ID3D12Resource,
};

pub(crate) const SLAB: u64 = 256 << 10;
pub(crate) const MOST: u64 = SLAB - STEP;
const STEP: u64 = 64 << 10;

#[derive(Debug, Default)]
struct Cutter {
    used: u64,
}

impl Cutter {
    fn cut(&mut self, size: u64) -> Option<u64> {
        if size > MOST {
            return None;
        }
        let size = size.max(1).next_multiple_of(STEP);
        let at = self.used;
        if at + size > SLAB {
            return None;
        }
        self.used = at + size;
        Some(at)
    }
}

struct Filling {
    heap: ID3D12Heap,
    cutter: Cutter,
}

static FILLING: Mutex<Option<Filling>> = Mutex::new(None);
static PLACED: AtomicU64 = AtomicU64::new(0);
static HEAPS: AtomicU64 = AtomicU64::new(0);
static REFUSED: AtomicU64 = AtomicU64::new(0);

fn enabled() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| {
        let asked = std::env::var("SANJAKE_PACK_COPIES").ok();
        match asked.as_deref().map(|v| v.trim().to_ascii_lowercase()).as_deref() {
            Some("0" | "off" | "false" | "no") => false,
            Some("1" | "on" | "true" | "yes") => true,
            _ => crate::host::host().is_some_and(|h| h.is_amd() || h.adapter_memory() < (10 << 30)),
        }
    })
}

fn new_slab() -> Option<ID3D12Heap> {
    let host = crate::host::host()?;
    let desc = D3D12_HEAP_DESC {
        SizeInBytes: SLAB,
        Properties: D3D12_HEAP_PROPERTIES {
            Type: D3D12_HEAP_TYPE_DEFAULT,
            CPUPageProperty: D3D12_CPU_PAGE_PROPERTY_UNKNOWN,
            MemoryPoolPreference: D3D12_MEMORY_POOL_UNKNOWN,
            CreationNodeMask: 0,
            VisibleNodeMask: 0,
        },
        Alignment: 0,
        Flags: D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS,
    };
    let mut heap: Option<ID3D12Heap> = None;
    // SAFETY: plain heap creation on live device.
    let heap = unsafe { host.device.CreateHeap(&desc, &mut heap) }.ok().and(heap)?;
    crate::host::name(&heap, || "small host copies, 256 KiB heap".to_owned());
    if HEAPS.fetch_add(1, Relaxed) == 0 {
        tracing::info!(
            slab_kib = SLAB >> 10,
            most_kib = MOST >> 10,
            "host copies: packing small copies into 256 KiB shared heaps (SANJAKE_PACK_COPIES)"
        );
    }
    Some(heap)
}

fn place(size: u64) -> Option<(ID3D12Heap, u64)> {
    let mut filling = FILLING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(f) = filling.as_mut()
        && let Some(offset) = f.cutter.cut(size)
    {
        return Some((f.heap.clone(), offset));
    }
    let heap = new_slab()?;
    let mut cutter = Cutter::default();
    let offset = cutter.cut(size)?;
    *filling = Some(Filling { heap: heap.clone(), cutter });
    Some((heap, offset))
}

pub(crate) fn buffer(size: u64, make: impl FnOnce(&ID3D12Heap, u64) -> Option<ID3D12Resource>) -> Option<ID3D12Resource> {
    if size > MOST || !enabled() {
        return None;
    }
    let placed = place(size)
        .and_then(|(heap, offset)| make(&heap, offset).filter(|buf| crate::poolheap::hold_plain(buf, &heap)));
    match placed {
        Some(_) => PLACED.fetch_add(1, Relaxed),
        None => REFUSED.fetch_add(1, Relaxed),
    };
    placed
}
