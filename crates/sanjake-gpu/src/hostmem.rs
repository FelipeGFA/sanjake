//! The memory the layer takes on the host device, by pool: what each pool
//! holds now, in every build, for a log line ([`second`]) and the
//! performance panel (`crate::overlay::perf`).
//!
//! A pool is a purpose, as one tuning memory names it ([`Pool`]); the
//! maker of a resource names the pool, as a parameter of the function that
//! makes it (`Host::uav_buffer` and its kin, `crate::heaps::buffer`). Each
//! count says where the memory lies ([`Place`], from the heap's
//! properties): the card's own memory (heap types DEFAULT and GPU_UPLOAD,
//! a custom heap in pool L1) or the PC's (UPLOAD, READBACK, the custom
//! write-back heap of `Host::shared_buffer`).
//!
//! What is counted, and its bytes:
//! - A committed resource ([`committed`]): a buffer's width on 64 KiB (the
//!   step D3D12 places a buffer on), a texture's `GetResourceAllocationInfo`
//!   size.
//! - A heap used whole by one maker ([`heap`]): its size. A resource placed
//!   in it takes nothing more (`Host::uav_buffer_from`).
//! - A piece of a heap of `crate::heaps`' ([`piece`]): the piece's length,
//!   in the maker's pool; the heaps themselves ([`heap_of_pieces`]) are
//!   counted apart, and what pieces do not take of them is their free
//!   space.
//! - The textures the title places (`crate::texheap`): D3D12 Memory
//!   Allocator's own counts of its heaps and of the pieces taken, read when
//!   the account is read; the pieces are [`Pool::Streamed`], the rest of
//!   those heaps is free space.
//!
//! What is done with the account, the card's budget and what each pool
//! gives up for it, is `crate::cardmem`; its figures end the line.
//!
//! So the pools on the card and the free space of the layer's heaps there
//! are the card's memory the layer took. The system's count of the card's
//! memory in use (`Host::video_memory_groups`) less that is memory nothing
//! here names: the runtime's and the driver's own, DLSS's, the swap chain,
//! pipelines, descriptor and query heaps (not counted: small, and their
//! memory is the host's to lay out).
//!
//! A count ends when the host destroys the object: a private-data object of
//! the resource's or the heap's ([`Tag`]), which the host releases then, as
//! `crate::host`'s `Gone` and `crate::heaps`' pieces are; no release path
//! has to know of the account. A piece of `crate::heaps` is taken out by
//! that module's own private data, so a piece costs two atomic adds and
//! nothing else. The counts are atomics, read without a lock of the
//! layer's by the panel four times a second ([`now`]).

use std::ffi::c_void;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use windows::Win32::Graphics::Direct3D12::*;
use windows::core::{GUID, HRESULT, IUnknown, Interface};

/// What memory is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Pool {
    /// The textures the title places in its memory and streams: pieces of
    /// D3D12 Memory Allocator's heaps (`crate::texheap`), the kept mip
    /// textures among them (`crate::mips`).
    Streamed = 0,
    /// The title's texture objects (its render targets and the other
    /// textures it makes as objects, `crate::resource` `host_texture`),
    /// their depth twins and the buffers copies between twins and aliased
    /// textures go through.
    Textures,
    /// Host copies of title memory (`crate::shadow`): buffers on the card,
    /// windows mapped on the card or in the PC's memory, buffer objects'
    /// copies, the hashes of copies' pieces on the card.
    Copies,
    /// The title's graphics heap fed on the card (`crate::heapfeed`,
    /// `Host::uav_buffer_in_heap`).
    FedHeap,
    /// The buffers streamed geometry is cut from (`crate::pieces`).
    Geometry,
    /// Ray tracing (`crate::rt`): structures, scratch, the positions' pool,
    /// decoded inputs, instance arrays, counts.
    RayTracing,
    /// What binding takes: the lists' scratch chunks and constants on the
    /// card, indirect work's budget and arguments, the shift table
    /// (`crate::descriptor::host`), the walks' directory and tables
    /// (`crate::memory`), buffers a list's copy goes through.
    Bind,
    /// Frame generation's own textures (`crate::dlssfg`).
    FrameGen,
    /// The sharpening pass's copy of the upscaled picture (`crate::sharpen`).
    Sharpen,
    /// Ray Reconstruction's guide textures (`crate::rr`).
    RayReconstruction,
    /// Upload and staging memory the CPU fills for the card to read.
    Upload,
    /// Memory the card writes for the CPU to read: read-back buffers,
    /// textures' read-back buffers (`crate::copyback`), what shaders wrote
    /// to copies fetched back, occlusion query results.
    ReadBack,
    /// Diagnostics and timing: time stamps, the pass recorder, captures.
    Diagnostics,
    /// The heaps the title's alias pool's host copies share
    /// (`crate::poolheap`); without sharing those copies are with the
    /// texture objects and the title memory copies.
    AliasPool,
}

/// Every pool, in [`Pool`]'s order.
pub(crate) const POOLS: [Pool; 14] = [
    Pool::Streamed,
    Pool::Textures,
    Pool::Copies,
    Pool::FedHeap,
    Pool::Geometry,
    Pool::RayTracing,
    Pool::Bind,
    Pool::FrameGen,
    Pool::Sharpen,
    Pool::RayReconstruction,
    Pool::Upload,
    Pool::ReadBack,
    Pool::Diagnostics,
    Pool::AliasPool,
];
const N: usize = POOLS.len();

impl Pool {
    /// Its name in the log line and on the panel (20 characters at most).
    pub(crate) fn name(self) -> &'static str {
        let (key, fallback) = match self {
            Pool::Streamed => ("pool.streamed", "streamed textures"),
            Pool::Textures => ("pool.textures", "texture objects"),
            Pool::Copies => ("pool.copies", "title memory copies"),
            Pool::FedHeap => ("pool.fed_heap", "fed graphics heap"),
            Pool::Geometry => ("pool.geometry", "geometry pieces"),
            Pool::RayTracing => ("pool.ray_tracing", "ray tracing"),
            Pool::Bind => ("pool.bind", "bind scratch, tables"),
            Pool::FrameGen => ("pool.frame_gen", "frame generation"),
            Pool::Sharpen => ("pool.sharpen", "sharpening"),
            Pool::RayReconstruction => ("pool.ray_reconstruction", "ray reconstruction"),
            Pool::Upload => ("pool.upload", "upload, staging"),
            Pool::ReadBack => ("pool.read_back", "read-backs"),
            Pool::Diagnostics => ("pool.diagnostics", "diagnostics"),
            Pool::AliasPool => ("pool.alias_pool", "alias pool, shared"),
        };
        sanjake_core::i18n::lookup(key).unwrap_or(fallback)
    }
}

/// Where memory lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub(crate) enum Place {
    /// The card's own memory.
    Card = 0,
    /// The PC's memory.
    Pc = 1,
}

/// Where a heap of `heap`'s properties lies.
pub(crate) fn place_of(heap: &D3D12_HEAP_PROPERTIES) -> Place {
    match heap.Type {
        D3D12_HEAP_TYPE_DEFAULT | D3D12_HEAP_TYPE_GPU_UPLOAD => Place::Card,
        D3D12_HEAP_TYPE_CUSTOM if heap.MemoryPoolPreference == D3D12_MEMORY_POOL_L1 => Place::Card,
        _ => Place::Pc,
    }
}

/// Bytes alive by pool and place: committed resources, heaps used whole,
/// pieces of `crate::heaps`' heaps (not `crate::texheap`'s, read at
/// [`now`]).
static BYTES: [[AtomicU64; 2]; N] = [const { [const { AtomicU64::new(0) }; 2] }; N];
/// `crate::heaps`' heaps by place, and the bytes of their pieces taken.
static HEAPS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
static IN_HEAPS: [AtomicU64; 2] = [const { AtomicU64::new(0) }; 2];
/// Objects that took no private data, so are not counted (said once).
static UNTAGGED: AtomicU64 = AtomicU64::new(0);

static ADDED: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];
static RETURNED: [AtomicU64; N] = [const { AtomicU64::new(0) }; N];

fn track(pool: usize, place: usize) -> bool {
    place == Place::Card as usize && (pool == Pool::Geometry as usize || pool == Pool::RayTracing as usize)
        && crate::cardzones::times()
}

fn add(pool: Pool, place: Place, bytes: u64) {
    if track(pool as usize, place as usize) {
        ADDED[pool as usize].fetch_add(bytes, Ordering::Relaxed);
    }
    BYTES[pool as usize][place as usize].fetch_add(bytes, Ordering::Relaxed);
}

fn sub(pool: usize, place: usize, bytes: u64) {
    if track(pool, place) {
        RETURNED[pool].fetch_add(bytes, Ordering::Relaxed);
    }
    BYTES[pool][place].fetch_sub(bytes, Ordering::Relaxed);
}

/// The bytes the host device gives a resource described by `desc`
/// (`GetResourceAllocationInfo`'s size), remembered by the description: the
/// answer is the device's for a description, and the same texture shape is
/// asked about several times as it is placed, counted and made again (a
/// call into the driver each, by the thousand a second while streaming).
/// `None` without a host device.
pub(crate) fn allocation_bytes(desc: &D3D12_RESOURCE_DESC) -> Option<u64> {
    type Key = (i32, u64, u64, u32, u16, u16, i32, u32, u32, i32, i32);
    /// More shapes than this and the memory starts again (a bound, not a
    /// size ever expected).
    const MOST: usize = 1 << 16;
    static SIZES: std::sync::Mutex<Option<std::collections::HashMap<Key, u64>>> = std::sync::Mutex::new(None);
    let key: Key = (
        desc.Dimension.0,
        desc.Alignment,
        desc.Width,
        desc.Height,
        desc.DepthOrArraySize,
        desc.MipLevels,
        desc.Format.0,
        desc.SampleDesc.Count,
        desc.SampleDesc.Quality,
        desc.Layout.0,
        desc.Flags.0,
    );
    if let Some(&bytes) = SIZES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|m| m.get(&key)) {
        return Some(bytes);
    }
    let host = crate::host::host()?;
    // SAFETY: a plain query on a live device.
    let bytes = unsafe { host.device.GetResourceAllocationInfo(0, &[*desc]).SizeInBytes };
    let mut sizes = SIZES.lock().unwrap_or_else(|e| e.into_inner());
    let sizes = sizes.get_or_insert_with(Default::default);
    if sizes.len() >= MOST {
        sizes.clear();
    }
    sizes.insert(key, bytes);
    Some(bytes)
}

/// `resource`, made committed in a heap of `heap`'s properties, is counted
/// into `pool` until the host destroys it.
pub(crate) fn committed(pool: Pool, heap: &D3D12_HEAP_PROPERTIES, resource: &ID3D12Resource) {
    // SAFETY: a plain query of a live resource.
    let desc = unsafe { resource.GetDesc() };
    let bytes = if desc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER {
        desc.Width.next_multiple_of(64 << 10)
    } else {
        let Some(bytes) = allocation_bytes(&desc) else { return };
        bytes
    };
    tag(resource, pool, place_of(heap), bytes);
}

/// `heap`, made for `pool` and used whole by it, is counted into it until
/// the host destroys it.
pub(crate) fn heap(pool: Pool, heap: &ID3D12Heap) {
    // SAFETY: a plain query of a live heap.
    let desc = unsafe { heap.GetDesc() };
    tag(heap, pool, place_of(&desc.Properties), desc.SizeInBytes);
}

/// A heap of `crate::heaps`' of `bytes` was made at `place`;
/// [`heap_of_pieces_gone`] when it is released.
pub(crate) fn heap_of_pieces(place: Place, bytes: u64) {
    HEAPS[place as usize].fetch_add(bytes, Ordering::Relaxed);
}

/// A heap [`heap_of_pieces`] counted was released.
pub(crate) fn heap_of_pieces_gone(place: Place, bytes: u64) {
    HEAPS[place as usize].fetch_sub(bytes, Ordering::Relaxed);
}

/// A piece of `bytes` of a heap of `crate::heaps`' at `place` was taken for
/// `pool`; [`piece_back`] when it is given back.
pub(crate) fn piece(pool: Pool, place: Place, bytes: u64) {
    add(pool, place, bytes);
    IN_HEAPS[place as usize].fetch_add(bytes, Ordering::Relaxed);
}

/// A piece [`piece`] counted was given back.
pub(crate) fn piece_back(pool: Pool, place: Place, bytes: u64) {
    sub(pool as usize, place as usize, bytes);
    IN_HEAPS[place as usize].fetch_sub(bytes, Ordering::Relaxed);
}

/// Counts `bytes` at `place` into `pool` until the host destroys `object`.
fn tag(object: &ID3D12Object, pool: Pool, place: Place, bytes: u64) {
    if place == Place::Card {
        crate::vramtrace::counted(bytes);
    }
    let tag = Box::into_raw(Box::new(Tag { methods: &METHODS, refs: AtomicU32::new(1), pool, place, bytes }));
    // SAFETY: a COM object of ours, its first field its method table; the
    // `IUnknown` made here owns the reference it was made with.
    let unknown = unsafe { IUnknown::from_raw(tag.cast()) };
    // Counted first: the host may release the tag at once on a refusal.
    add(pool, place, bytes);
    crate::residency::set(object, pool, place);
    // SAFETY: a plain call on a live object; the host takes a reference of
    // its own and releases it when it destroys the object.
    if let Err(e) = unsafe { object.SetPrivateDataInterface(&KEY, &unknown) } {
        // `unknown` goes here and takes the bytes out again.
        if UNTAGGED.fetch_add(1, Ordering::Relaxed) == 0 {
            tracing::warn!(error = %e, pool = pool.name(), bytes, "memory account: a host object takes no private data and is not counted (said once; counted)");
        }
    }
}

/// A counted object's pool, place and bytes: private data of the object, a
/// minimal COM object (its first field the table of `IUnknown`'s three
/// methods) whose last release takes the bytes out.
#[repr(C)]
struct Tag {
    methods: &'static Methods,
    refs: AtomicU32,
    pool: Pool,
    place: Place,
    bytes: u64,
}

#[repr(C)]
struct Methods {
    query: unsafe extern "system" fn(*mut c_void, *const GUID, *mut *mut c_void) -> HRESULT,
    add_ref: unsafe extern "system" fn(*mut c_void) -> u32,
    release: unsafe extern "system" fn(*mut c_void) -> u32,
}

static METHODS: Methods = Methods { query: Tag::query, add_ref: Tag::add_ref, release: Tag::release };

/// The key of a [`Tag`] in an object's private data.
const KEY: GUID = GUID::from_u128(0x2b7e_41c9_d305_4a86_b1f2_6c0e_93a5_d71b);

impl Tag {
    unsafe extern "system" fn query(this: *mut c_void, iid: *const GUID, out: *mut *mut c_void) -> HRESULT {
        if out.is_null() {
            return windows::Win32::Foundation::E_POINTER;
        }
        // SAFETY: the caller's pointers; `this` is a live `Tag`.
        unsafe {
            if !iid.is_null() && *iid == IUnknown::IID {
                Tag::add_ref(this);
                *out = this;
                return windows::Win32::Foundation::S_OK;
            }
            *out = std::ptr::null_mut();
        }
        windows::Win32::Foundation::E_NOINTERFACE
    }

    unsafe extern "system" fn add_ref(this: *mut c_void) -> u32 {
        // SAFETY: a live `Tag`.
        unsafe { &*this.cast::<Tag>() }.refs.fetch_add(1, Ordering::Relaxed) + 1
    }

    unsafe extern "system" fn release(this: *mut c_void) -> u32 {
        // SAFETY: a live `Tag`.
        let left = unsafe { &*this.cast::<Tag>() }.refs.fetch_sub(1, Ordering::AcqRel) - 1;
        if left == 0 {
            // SAFETY: the last reference: made by `Box::into_raw` in `tag`.
            let tag = unsafe { Box::from_raw(this.cast::<Tag>()) };
            sub(tag.pool as usize, tag.place as usize, tag.bytes);
        }
        left
    }
}

/// The account as it stands.
pub(crate) struct Account {
    /// Bytes by pool and place.
    pub(crate) pools: [[u64; 2]; N],
    /// The free space of the layer's heaps by place, and of it what is in
    /// the streamed textures' heaps (on the card).
    pub(crate) free: [u64; 2],
    pub(crate) streamed_free: u64,
}

impl Account {
    /// What the layer took at `place`: its pools and its heaps' free space.
    pub(crate) fn total(&self, place: Place) -> u64 {
        self.pools.iter().map(|p| p[place as usize]).sum::<u64>() + self.free[place as usize]
    }

    /// The pools at `place` with bytes, largest first.
    pub(crate) fn largest(&self, place: Place) -> Vec<(Pool, u64)> {
        let mut pools: Vec<(Pool, u64)> =
            POOLS.iter().map(|&p| (p, self.pools[p as usize][place as usize])).filter(|&(_, b)| b > 0).collect();
        pools.sort_by_key(|&(_, b)| std::cmp::Reverse(b));
        pools
    }
}

/// Reads the account: atomics, and D3D12 Memory Allocator's own counts
/// (`crate::texheap::bytes`, under the allocator's budget lock, which it
/// writes only when it asks the system for the budget; no lock of the
/// layer's).
pub(crate) fn now() -> Account {
    let mut pools = [[0u64; 2]; N];
    for (p, bytes) in pools.iter_mut().zip(&BYTES) {
        *p = [0, 1].map(|i| bytes[i].load(Ordering::Relaxed));
    }
    let free_of = |i: usize| HEAPS[i].load(Ordering::Relaxed).saturating_sub(IN_HEAPS[i].load(Ordering::Relaxed));
    let mut free = [free_of(0), free_of(1)];
    let [heaps, taken] = crate::texheap::bytes().unwrap_or_default();
    let streamed_free = heaps.saturating_sub(taken);
    pools[Pool::Streamed as usize][Place::Card as usize] += taken;
    free[Place::Card as usize] += streamed_free;
    Account { pools, free, streamed_free }
}

/// The title's write-combined heap's allocator object, 0 until named
/// ([`title_wc_heap`]).
static TITLE_WC_HEAP: AtomicU64 = AtomicU64::new(0);

/// Names the title's write-combined heap's allocator (the object's address;
/// `sanjake_game::hooks::Capacities::wc_heap_allocator`), for the line's
/// reading of how full that heap is: the title stops at a break when an
/// allocation finds no room in it.
pub fn title_wc_heap(allocator: usize) {
    TITLE_WC_HEAP.store(allocator as u64, Ordering::Relaxed);
}

/// The title's write-combined heap as its allocator counts it: bytes
/// handed out, the heap's size, and the largest allocation made so far.
/// Zeros before the title made the heap.
fn title_wc_heap_use() -> Option<[u64; 3]> {
    let allocator = TITLE_WC_HEAP.load(Ordering::Relaxed) as usize;
    if allocator == 0 {
        return None;
    }
    // SAFETY: a static object of the title's image, named by the build's
    // table; three aligned u64 fields the title writes under its own lock,
    // read here as figures for a log line.
    Some([88, 48, 128].map(|at| unsafe { ((allocator + at) as *const u64).read_volatile() }))
}

/// How often the line is written: in a diagnostics log (debug level) every 30 s; in a
/// release log every five minutes, so a player's log shows where the PC's and the card's
/// memory go (8 December: 23 GB committed, the layer's share not visible in a release log).
const EVERY: Duration = Duration::from_secs(30);
const EVERY_RELEASE: Duration = Duration::from_secs(300);
/// How often the line is written when `SANJAKE_MEM_LOG=1` is set in release builds.
const EVERY_MEM_LOG: Duration = Duration::from_secs(10);

fn mem_log_enabled() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("SANJAKE_MEM_LOG").as_deref() == Ok("1"))
}

/// When the line was last written, in milliseconds from [`START`]; whether
/// the card's use was above its budget at the last look.
static START: OnceLock<Instant> = OnceLock::new();
static WRITTEN: AtomicU64 = AtomicU64::new(0);
static OVER: AtomicBool = AtomicBool::new(false);

// Clancy cbc35cb + lowram / Vodka ram: sample both commit headroom and
// available physical RAM outside the streaming lock. On 16 GiB PCs with a
// large pagefile, commit headroom stays high even while physical RAM runs out
// and Windows compresses/pages working set. Hysteresis bands avoid cycling.
static COMMIT_PRESSURE: AtomicU32 = AtomicU32::new(0);
static RAM_PRESSURE: AtomicU32 = AtomicU32::new(0);

fn commit_pressure(previous: u32, available: u64) -> u32 {
    const MIB: u64 = 1 << 20;
    match available / MIB {
        0..1536 => 2,
        1536..2560 if previous == 2 => 2,
        1536..3072 => 1,
        3072..5120 if previous != 0 => 1,
        _ => 0,
    }
}

fn ram_pressure(previous: u32, available: u64) -> u32 {
    const MIB: u64 = 1 << 20;
    match available / MIB {
        0..1280 => 2,
        1280..2048 if previous == 2 => 2,
        1280..2560 => 1,
        2560..3584 if previous != 0 => 1,
        _ => 0,
    }
}

pub fn commit_tight() -> bool {
    COMMIT_PRESSURE.load(Ordering::Relaxed) != 0 || RAM_PRESSURE.load(Ordering::Relaxed) >= 2
}

pub(crate) fn ram_tight() -> bool {
    RAM_PRESSURE.load(Ordering::Relaxed) != 0 || COMMIT_PRESSURE.load(Ordering::Relaxed) != 0
}

/// Critical memory pressure for shedding DirectStorage's decoded zlib cache:
/// keeps the working set intact under mild RAM pressure (avoiding CPU
/// re-inflate regressions) and sheds only when commit or physical RAM is
/// critically low.
pub fn inflate_pressure() -> bool {
    COMMIT_PRESSURE.load(Ordering::Relaxed) >= 2 || RAM_PRESSURE.load(Ordering::Relaxed) >= 2
}

pub(crate) fn idle_mip_limit(limit: u64) -> u64 {
    let level = COMMIT_PRESSURE.load(Ordering::Relaxed).max(RAM_PRESSURE.load(Ordering::Relaxed));
    match level {
        2 => 0,
        1 => limit / 2,
        _ => limit,
    }
}

#[test]
fn commit_pressure_recovers_only_after_the_headroom_margin() {
    const MIB: u64 = 1 << 20;
    assert_eq!(commit_pressure(0, 3072 * MIB), 0);
    assert_eq!(commit_pressure(0, 3071 * MIB), 1);
    assert_eq!(commit_pressure(1, 1535 * MIB), 2);
    assert_eq!(commit_pressure(2, 2559 * MIB), 2);
    assert_eq!(commit_pressure(2, 2560 * MIB), 1);
    assert_eq!(commit_pressure(1, 5119 * MIB), 1);
    assert_eq!(commit_pressure(1, 5120 * MIB), 0);
    assert_eq!(ram_pressure(0, 2560 * MIB), 0);
    assert_eq!(ram_pressure(0, 2559 * MIB), 1);
    assert_eq!(ram_pressure(1, 1279 * MIB), 2);
    assert_eq!(ram_pressure(2, 2047 * MIB), 2);
    assert_eq!(ram_pressure(2, 2048 * MIB), 1);
    assert_eq!(ram_pressure(1, 3583 * MIB), 1);
    assert_eq!(ram_pressure(1, 3584 * MIB), 0);
}

/// Once a second (the frame line's): writes the account's line every
/// [`EVERY`], and at once when the card's use first passes its budget.
pub(crate) fn second() {
    static WATCH: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| {
        let name = "SANJAKE_COMMIT_PRESSURE";
        std::env::var_os(name).map_or_else(|| !crate::host::on_wine(), |_| sanjake_core::switch::on(name))
    });
    if *WATCH {
        if let Some(available) = crate::host::available_commit_headroom() {
            let previous = COMMIT_PRESSURE.load(Ordering::Relaxed);
            let level = commit_pressure(previous, available);
            if previous != level {
                COMMIT_PRESSURE.store(level, Ordering::Relaxed);
                tracing::info!(level, available_mib = available >> 20, "commit pressure changed for idle textures and decompression cache");
            }
        }
        if let Some(avail_phys) = crate::host::available_physical_ram() {
            let previous = RAM_PRESSURE.load(Ordering::Relaxed);
            let level = ram_pressure(previous, avail_phys);
            if previous != level {
                RAM_PRESSURE.store(level, Ordering::Relaxed);
                tracing::info!(level, available_mib = avail_phys >> 20, "physical RAM pressure changed for idle caches and streaming arena");
            }
        }
        let pressure = COMMIT_PRESSURE.load(Ordering::Relaxed).max(RAM_PRESSURE.load(Ordering::Relaxed));
        if pressure > 0 {
            crate::mips::trim_read_pool(pressure);
        }
    }
    let every = if tracing::enabled!(tracing::Level::DEBUG) { EVERY } else { EVERY_RELEASE };
    // (vodka returns here unless `SANJAKE_MEM_LOG` or the debug level is on; this tree's
    // report also comes in a release build, at the longer interval.)
    let force_info = mem_log_enabled() || crate::cardzones::times();
    let start = *START.get_or_init(Instant::now);
    let now = start.elapsed().as_millis() as u64;
    let groups = crate::host::host().and_then(|h| h.video_memory_groups());
    let over = groups.is_some_and(|[own, _]| own[1] > own[0]);
    let was_over = OVER.swap(over, Ordering::Relaxed);
    let passed = over && !was_over;
    let every = if force_info { EVERY_MEM_LOG } else { every };
    if !passed && now < WRITTEN.load(Ordering::Relaxed) + every.as_millis() as u64 {
        return;
    }
    WRITTEN.store(now, Ordering::Relaxed);
    line(groups, passed, force_info);
}

/// The account's line. The kept mip textures' bytes in it are read under
/// the mip handles' lock (`crate::mips::kept_bytes`): once a line, not by
/// the panel.
fn line(groups: Option<[[u64; 4]; 2]>, passed: bool, as_info: bool) {
    let mb = |b: u64| b >> 20;
    let a = now();
    if as_info || passed {
        crate::rt::compaction_line();
    }
    if crate::cardzones::times() {
        crate::residency::paging_line();
        for pool in [Pool::RayTracing, Pool::Geometry] {
            let i = pool as usize;
            tracing::info!(?pool, allocated = ADDED[i].load(Ordering::Relaxed),
                returned = RETURNED[i].load(Ordering::Relaxed), live = a.pools[i][Place::Card as usize],
                "card allocations (cumulative bytes and current live bytes)");
        }
        crate::sparse::retention_line();
        let buffers = crate::heaps::empty_card_bytes();
        let textures = crate::texheap::empty_bytes();
        tracing::info!(free = a.free[Place::Card as usize], empty_buffers = buffers,
            buffer_removed_total = crate::heaps::RETURNED_CARD.load(Ordering::Relaxed),
            texture_trimmed_total = crate::texheap::TRIMMED.load(Ordering::Relaxed),
            empty_textures = textures, "card heap bytes (only whole empty heaps reclaimable without moves)");
    }
    let kept = crate::mips::kept_bytes();
    let list = |place: Place| {
        a.largest(place)
            .iter()
            .map(|&(p, b)| {
                if p == Pool::Streamed {
                    format!("{} {} (kept mip textures {})", p.name(), mb(b), mb(kept))
                } else {
                    format!("{} {}", p.name(), mb(b))
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let card = a.total(Place::Card);
    let system = groups.map_or_else(
        || "the system reports no figures".to_owned(),
        |[own, shared]| {
            format!(
                "the system's count: the card's own memory in use {} of a budget of {}, the PC's shared with the card in \
                 use {} of {}; on the card and in no pool (the runtime's and the driver's, DLSS's, the swap chain, \
                 pipelines, descriptor heaps): {}",
                mb(own[1]),
                mb(own[0]),
                mb(shared[1]),
                mb(shared[0]),
                (own[1] as i64 - card as i64) / (1 << 20)
            )
        },
    );
    let text = format!(
        "the layer's memory on the host device, MB{}: on the card {}: {}; free in the layer's heaps there {} (of it in the \
         streamed textures' heaps {}); in the PC's memory {}: {}; free in the layer's heaps there {}; {}{}{}{}{}",
        if passed { ", as the card's use passes its budget" } else { "" },
        mb(card),
        list(Place::Card),
        mb(a.free[0]),
        mb(a.streamed_free),
        mb(a.total(Place::Pc)),
        list(Place::Pc),
        mb(a.free[1]),
        system,
        match title_wc_heap_use() {
            Some([used, size, largest]) if size > 0 => format!(
                "; the title's write-combined heap: {} of {} handed out, its largest allocation {}{}",
                mb(used),
                mb(size),
                mb(largest),
                match crate::wcdemand::figures() {
                    Some(([now, most, outside, refused], [commits, commit_ms, decommits, decommit_ms])) => format!(
                        ", committed for it {} (at most {}), {outside} pages committed for an access outside an \
                         allocation, {refused} commits refused, {commits:.1} commits ({commit_ms:.3} ms) and \
                         {decommits:.1} decommits ({decommit_ms:.3} ms) a frame",
                        mb(now),
                        mb(most)
                    ),
                    None => ", committed whole".to_owned(),
                }
            ),
            _ => String::new(),
        },
        match UNTAGGED.load(Ordering::Relaxed) {
            0 => String::new(),
            n => format!("; {n} objects not counted (they took no private data)"),
        },
        match crate::residency::counts() {
            (0, 0) => String::new(),
            (set, failed) => format!("; residency priority set on {set} objects ({failed} refused)"),
        },
        crate::cardmem::line(&a, kept)
    );
    if tracing::enabled!(tracing::Level::DEBUG) {
        tracing::debug!("{text}");
    } else {
        tracing::info!("{text}");
    }
    tracing::info!("the layer's heaps of placed buffers, MB: {}", crate::heaps::line());
}
