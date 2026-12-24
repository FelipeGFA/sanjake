//! `SANJAKE_TITLE_PSO_CACHE`: lock-free per-thread 2-way cache (256 entries,
//! 16 KiB/thread) in front of the title's global-lock pipeline lookup
//! (`+0xB5A5D0`), keyed by the exact inputs hashed by the lookup and
//! invalidated via an epoch counter across teardowns (`+0x2482C70`).

use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

pub(super) const SWITCH: &str = "SANJAKE_TITLE_PSO_CACHE";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mode {
    On,
    Verify,
}

pub(super) const DEFAULT: Option<Mode> = Some(Mode::On);
pub(super) const REPORT_EVERY: std::time::Duration = std::time::Duration::from_secs(30);

pub(super) fn mode() -> Option<Mode> {
    let words = ["0", "off", "false", "no", "1", "on", "true", "yes", "verify"];
    match sanjake_core::switch::word(SWITCH, &words) {
        None => DEFAULT,
        Some(w) if w.eq_ignore_ascii_case("verify") => Some(Mode::Verify),
        Some(w) if ["1", "on", "true", "yes"].iter().any(|on| on.eq_ignore_ascii_case(w)) => Some(Mode::On),
        Some(_) => None,
    }
}

const LOOKUP_AT: usize = 0xB5_A5D0;
const LOOKUP_ENTRY: usize = 6;
const LOOKUP_READS: [u8; 196] = [
    0x41, 0x57, 0x41, 0x56, 0x41, 0x55, 0x41, 0x54, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x58, 0x48, 0x8B, 0x01, 0x48, 0x89, 0xCE, 0x48,
    0x8B, 0x49, 0x08, 0x49, 0xBF, 0xB1, 0xBF, 0x6F, 0xD0, 0xC4, 0x95, 0x1E, 0x65, 0x88, 0x54, 0x24, 0x2F, 0x4C, 0x8B, 0x70, 0x68, 0x48, 0x85,
    0xC9, 0x0F, 0x85, 0xF0, 0x06, 0x00, 0x00, 0x31, 0xFF, 0x80, 0x7E, 0x1F, 0x00, 0x48, 0x8D, 0x56, 0x12, 0x4C, 0x8D, 0x05, 0x2A, 0xC9, 0x27,
    0x09, 0x0F, 0xB7, 0x46, 0x10, 0x48, 0x8D, 0x0D, 0xAF, 0xD8, 0xA4, 0x06, 0x4C, 0x8D, 0x0D, 0x48, 0xAA, 0xA4, 0x06, 0x49, 0xBD, 0x00, 0x00,
    0x00, 0x00, 0xFF, 0xFF, 0xFF, 0xFF, 0x48, 0x8B, 0x44, 0xC1, 0x10, 0x48, 0x8D, 0x4E, 0x17, 0x4C, 0x0F, 0x45, 0xC2, 0x41, 0x0F, 0xB7, 0x10,
    0x4C, 0x8D, 0x05, 0x76, 0xB2, 0xA4, 0x06, 0x4C, 0x8B, 0x60, 0x08, 0x49, 0x8B, 0x54, 0xD0, 0x10, 0x44, 0x0F, 0xB6, 0x46, 0x14, 0x4D, 0x01,
    0xFC, 0x4F, 0x8B, 0x44, 0xC1, 0x10, 0x48, 0x8B, 0x6A, 0x08, 0xBA, 0x09, 0x00, 0x00, 0x00, 0x49, 0x8B, 0x58, 0x08, 0x4C, 0x01, 0xFD, 0x4C,
    0x01, 0xFB, 0xE8, 0xE8, 0x82, 0x6D, 0x04, 0x0F, 0xB6, 0x4E, 0x16, 0x48, 0x8D, 0x15, 0xED, 0xA1, 0xA4, 0x06, 0x4C, 0x01, 0xF8, 0x4D, 0x01,
    0xFE, 0x4C, 0x8B, 0x04, 0xCA, 0x0F, 0xB6, 0x4E, 0x15, 0x83, 0xE1, 0x7F,
];
const TEARDOWN_AT: usize = 0x248_2C70;
const TEARDOWN_ENTRY: [u8; 10] = [0x41, 0x56, 0x56, 0x57, 0x55, 0x53, 0x48, 0x83, 0xEC, 0x20];

const MAIN_SIZE: usize = 0x75D_5AD8;
const MAIN_AT: usize = 0x75D_5AE0;
const BLEND: (usize, usize) = (0x75A_7EE0, 512);
const DEPTH: (usize, usize) = (0x75A_58D0, 270);
const RASTER: (usize, usize) = (0x75A_5080, 78);
const DEPTH_DEFAULT: usize = 0x9DD_6F40;

#[derive(Clone, Copy, Debug)]
struct Tables {
    main_size: usize,
    main_at: usize,
    blend: usize,
    depth: usize,
    raster: usize,
    depth_default: usize,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Key {
    program: u64,
    blend: u64,
    depth: u64,
    raster: u64,
    tail: u64,
    small: u32,
}

unsafe fn read<T: Copy>(at: usize) -> T {
    // SAFETY: by contract; title memory read as the lookup reads it.
    unsafe { (at as *const T).read_volatile() }
}

impl Tables {
    fn of(base: usize) -> Self {
        Tables {
            main_size: base + MAIN_SIZE,
            main_at: base + MAIN_AT,
            blend: base + BLEND.0,
            depth: base + DEPTH.0,
            raster: base + RASTER.0,
            depth_default: base + DEPTH_DEFAULT,
        }
    }

    unsafe fn live(&self) -> bool {
        // SAFETY: by contract.
        unsafe { read::<u32>(self.main_size) != 0 && read::<usize>(self.main_at) != 0 }
    }

    unsafe fn key(&self, desc: usize) -> Option<Key> {
        // SAFETY: descriptor + tables bounded by table lengths.
        unsafe {
            let program = read::<usize>(desc);
            if program == 0 {
                return None;
            }
            if read::<usize>(desc + 8) != 0 {
                let shader = read::<usize>(program + 8);
                if shader != 0 && read::<u8>(shader + 0x56) & 0x10 == 0 {
                    return None;
                }
            }
            let tail = read::<u64>(desc + 0x18);
            let slot = |table: (usize, usize), slot: usize| -> Option<usize> {
                let entry = (slot < table.1).then(|| read::<usize>(table.0 + slot * 8))?;
                (entry != 0).then_some(entry)
            };
            let depth_slot = if tail >> 56 == 0 { read::<u16>(self.depth_default) } else { read::<u16>(desc + 0x12) };
            let blend = slot((self.blend, BLEND.1), usize::from(read::<u16>(desc + 0x10)))?;
            let depth = slot((self.depth, DEPTH.1), usize::from(depth_slot))?;
            let raster = slot((self.raster, RASTER.1), usize::from(read::<u8>(desc + 0x14)))?;
            Some(Key {
                program: read::<u64>(program + 0x68),
                blend: read::<u64>(blend + 8),
                depth: read::<u64>(depth + 8),
                raster: read::<u64>(raster + 8),
                tail,
                small: u32::from(read::<u8>(desc + 0x15) & 0x7F)
                    | u32::from(read::<u8>(desc + 0x16)) << 8
                    | u32::from(read::<u8>(desc + 0x17)) << 16,
            })
        }
    }
}

#[repr(C, align(64))]
#[derive(Clone, Copy, Default)]
struct Kept {
    key: Key,
    epoch: u64,
    object: usize,
}

const _: () = assert!(std::mem::size_of::<Kept>() == 64);

const SETS: usize = 128;

struct Cache {
    sets: [[Kept; 2]; SETS],
    older: [u8; SETS],
}

impl Cache {
    fn new() -> Box<Self> {
        Box::new(Cache { sets: [[Kept::default(); 2]; SETS], older: [0; SETS] })
    }

    fn set(key: &Key) -> usize {
        let mut h = key.program
            ^ key.blend.rotate_left(17)
            ^ key.depth.rotate_left(31)
            ^ key.raster.rotate_left(47)
            ^ key.tail.wrapping_mul(0x9E37_79B9_7F4A_7C15)
            ^ u64::from(key.small).wrapping_mul(0xC2B2_AE3D_27D4_EB4F);
        h ^= h >> 29;
        h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 32;
        h as usize % SETS
    }
}

trait Keeps {
    fn find(&mut self, key: &Key, epoch: u64) -> Option<usize>;
    fn keep(&mut self, key: &Key, epoch: u64, object: usize);
}

impl Keeps for Cache {
    fn find(&mut self, key: &Key, epoch: u64) -> Option<usize> {
        let s = Self::set(key);
        let way = self.sets[s].iter().position(|k| k.epoch == epoch && k.key == *key)?;
        self.older[s] = 1 - way as u8;
        Some(self.sets[s][way].object)
    }

    fn keep(&mut self, key: &Key, epoch: u64, object: usize) {
        let s = Self::set(key);
        let way = self.sets[s].iter().position(|k| k.key == *key).unwrap_or(usize::from(self.older[s]));
        self.sets[s][way] = Kept { key: *key, epoch, object };
        self.older[s] = 1 - way as u8;
    }
}

thread_local! {
    static THREAD: RefCell<Option<Box<Cache>>> = const { RefCell::new(None) };
}

struct ThisThread;

impl ThisThread {
    fn with<R>(f: impl FnOnce(&mut Cache) -> R) -> Option<R> {
        THREAD.try_with(|cell| cell.try_borrow_mut().ok().map(|mut c| f(c.get_or_insert_with(Cache::new)))).ok().flatten()
    }
}

impl Keeps for ThisThread {
    fn find(&mut self, key: &Key, epoch: u64) -> Option<usize> {
        Self::with(|c| c.find(key, epoch)).flatten()
    }

    fn keep(&mut self, key: &Key, epoch: u64, object: usize) {
        Self::with(|c| c.keep(key, epoch, object));
    }
}

struct State {
    epoch: AtomicU64,
    seen_live: AtomicBool,
    verify: AtomicBool,
    kept: AtomicU64,
    checked: AtomicU64,
    differed: AtomicU64,
    next_report_ms: AtomicU64,
}

impl State {
    const fn new() -> Self {
        State {
            epoch: AtomicU64::new(1),
            seen_live: AtomicBool::new(false),
            verify: AtomicBool::new(false),
            kept: AtomicU64::new(0),
            checked: AtomicU64::new(0),
            differed: AtomicU64::new(0),
            next_report_ms: AtomicU64::new(0),
        }
    }

    fn report_due(&self, now_ms: u64) -> bool {
        let due = self.next_report_ms.load(Ordering::Relaxed);
        if now_ms < due {
            return false;
        }
        let next = now_ms + REPORT_EVERY.as_millis() as u64;
        if self.next_report_ms.compare_exchange(due, next, Ordering::Relaxed, Ordering::Relaxed).is_err() || due == 0 {
            return false;
        }
        tracing::info!("title cpu: kept pipeline objects: {}", self.counts());
        true
    }

    fn counts(&self) -> String {
        format!(
            "kept={} checked={} differed={} ({SWITCH}=verify)",
            self.kept.load(Ordering::Relaxed),
            self.checked.load(Ordering::Relaxed),
            self.differed.load(Ordering::Relaxed)
        )
    }

    fn next_epoch(&self) {
        self.epoch.fetch_add(1, Ordering::AcqRel);
    }
}

static STATE: State = State::new();
static BASE: AtomicUsize = AtomicUsize::new(0);
static LOOKUP: AtomicUsize = AtomicUsize::new(0);
static TEARDOWN: AtomicUsize = AtomicUsize::new(0);

unsafe fn look_up(
    state: &State,
    tables: &Tables,
    keeps: &mut impl Keeps,
    desc: usize,
    at_once: u8,
    title: impl Fn() -> usize,
) -> usize {
    if state.verify.load(Ordering::Relaxed) {
        static START: std::sync::OnceLock<std::time::Instant> = std::sync::OnceLock::new();
        state.report_due(START.get_or_init(std::time::Instant::now).elapsed().as_millis() as u64);
    }
    if at_once != 0 {
        return title();
    }
    // SAFETY: by contract.
    unsafe {
        if !tables.live() {
            if state.seen_live.swap(false, Ordering::AcqRel) {
                state.next_epoch();
            }
            return title();
        }
        if !state.seen_live.load(Ordering::Relaxed) {
            state.seen_live.store(true, Ordering::Release);
        }
        let epoch = state.epoch.load(Ordering::Acquire);
        let Some(key) = tables.key(desc) else {
            return title();
        };
        if let Some(kept) = keeps.find(&key, epoch)
            && state.epoch.load(Ordering::Acquire) == epoch
        {
            if !state.verify.load(Ordering::Relaxed) {
                return kept;
            }
            let given = title();
            state.checked.fetch_add(1, Ordering::Relaxed);
            if given != kept {
                let n = state.differed.fetch_add(1, Ordering::Relaxed) + 1;
                if n <= 16 {
                    tracing::warn!(
                        "title cpu: a kept pipeline object {kept:#x} is not the lookup's {given:#x} ({SWITCH}=verify, {n} so far)"
                    );
                }
            }
            return given;
        }
        let object = title();
        if object != 0 && tables.live() && state.epoch.load(Ordering::Acquire) == epoch && tables.key(desc) == Some(key) {
            keeps.keep(&key, epoch, object);
            if state.verify.load(Ordering::Relaxed) {
                state.kept.fetch_add(1, Ordering::Relaxed);
            }
        }
        object
    }
}

type Lookup = extern "win64" fn(usize, usize, usize, usize) -> usize;

extern "win64" fn lookup(desc: usize, at_once: usize, r8: usize, r9: usize) -> usize {
    // SAFETY: the detour stored the original function before installation.
    let title: Lookup = unsafe { std::mem::transmute(LOOKUP.load(Ordering::Acquire)) };
    let tables = Tables::of(BASE.load(Ordering::Relaxed));
    // SAFETY: the title's descriptor and tables.
    unsafe { look_up(&STATE, &tables, &mut ThisThread, desc, at_once as u8, || title(desc, at_once, r8, r9)) }
}

extern "win64" fn teardown(rcx: usize, rdx: usize, r8: usize, r9: usize) -> usize {
    STATE.next_epoch();
    // SAFETY: as for the lookup.
    let title: Lookup = unsafe { std::mem::transmute(TEARDOWN.load(Ordering::Acquire)) };
    let r = title(rcx, rdx, r8, r9);
    STATE.next_epoch();
    if STATE.verify.load(Ordering::Relaxed) {
        tracing::info!("title cpu: the pipeline table torn down; kept pipeline objects: {}", STATE.counts());
    }
    r
}

/// # Safety
/// The image of build 1.0.2.1 is mapped at `base` and no title code runs yet.
pub(super) unsafe fn install(base: usize, verify: bool) -> Result<(), String> {
    // SAFETY: inside the mapped image, by contract.
    for (rva, bytes) in [(LOOKUP_AT, &LOOKUP_READS[..]), (TEARDOWN_AT, &TEARDOWN_ENTRY[..])] {
        if !unsafe { super::holds(base, rva, bytes) } {
            return Err(format!("title+{rva:#x} is not the code read"));
        }
    }
    BASE.store(base, Ordering::Relaxed);
    STATE.verify.store(verify, Ordering::Relaxed);
    // SAFETY: whole instructions verified above; teardown installed first so
    // no object is cached before its epoch can advance.
    unsafe {
        sanjake_loader::detour(base + TEARDOWN_AT, &TEARDOWN_ENTRY[..6], &[], teardown as *const () as usize, &TEARDOWN)
            .map_err(|e| e.to_string())?;
        sanjake_loader::detour(base + LOOKUP_AT, &LOOKUP_READS[..LOOKUP_ENTRY], &[], lookup as *const () as usize, &LOOKUP)
            .map_err(|e| format!("{e} (the teardown's epoch stays, harmless)"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct World {
        main: Box<[u64; 2]>,
        blend: Vec<usize>,
        depth: Vec<usize>,
        raster: Vec<usize>,
        depth_default: Box<u16>,
        states: Vec<Box<[u64; 2]>>,
        program: Box<[u64; 16]>,
        shader: Box<[u8; 0x60]>,
        desc: Box<[u8; 32]>,
    }

    impl World {
        fn new() -> Self {
            let states: Vec<Box<[u64; 2]>> = (0..8u64).map(|n| Box::new([0, 0x5157_0000 + n])).collect();
            let at = |n: usize| &*states[n] as *const [u64; 2] as usize;
            let mut blend = vec![0usize; BLEND.1];
            let mut depth = vec![0usize; DEPTH.1];
            let mut raster = vec![0usize; RASTER.1];
            (blend[3], blend[511], depth[5], depth[269], raster[7], raster[77]) = (at(0), at(1), at(2), at(3), at(4), at(5));
            depth[6] = at(6);
            let mut program = Box::new([0u64; 16]);
            program[0x68 / 8] = 0xABCD_0001;
            let mut w = World {
                main: Box::new([1, 0x1000]),
                blend,
                depth,
                raster,
                depth_default: Box::new(6),
                states,
                program,
                shader: Box::new([0; 0x60]),
                desc: Box::new([0; 32]),
            };
            w.desc[..8].copy_from_slice(&(w.program.as_ptr() as u64).to_le_bytes());
            w.desc[0x10..0x12].copy_from_slice(&3u16.to_le_bytes());
            w.desc[0x12..0x14].copy_from_slice(&5u16.to_le_bytes());
            w.desc[0x14] = 7;
            w.desc[0x15..0x20].copy_from_slice(&[0x81, 2, 3, 4, 5, 6, 7, 8, 9, 10, 0x2D]);
            w
        }

        fn tables(&self) -> Tables {
            Tables {
                main_size: self.main.as_ptr() as usize,
                main_at: self.main.as_ptr() as usize + 8,
                blend: self.blend.as_ptr() as usize,
                depth: self.depth.as_ptr() as usize,
                raster: self.raster.as_ptr() as usize,
                depth_default: &*self.depth_default as *const u16 as usize,
            }
        }

        fn desc(&self) -> usize {
            self.desc.as_ptr() as usize
        }

        fn key(&self) -> Option<Key> {
            // SAFETY: the test's memory.
            unsafe { self.tables().key(self.desc()) }
        }
    }

    fn lookups(state: &State, w: &World, cache: &mut Cache, at_once: u8, answer: usize, calls: &Cell<u32>) -> usize {
        // SAFETY: the test's memory.
        unsafe {
            look_up(state, &w.tables(), cache, w.desc(), at_once, || {
                calls.set(calls.get() + 1);
                answer
            })
        }
    }

    #[test]
    fn the_key_is_what_the_lookup_hashes() {
        let mut w = World::new();
        let k = w.key().expect("a key");
        assert_eq!((k.program, k.blend, k.depth, k.raster), (0xABCD_0001, 0x5157_0000, 0x5157_0002, 0x5157_0004));
        assert_eq!(k.small, 0x01 | 2 << 8 | 3 << 16);
        w.desc[0x1F] = 0;
        let k0 = w.key().unwrap();
        assert_eq!(k0.depth, 0x5157_0006);
        w.desc[0x1F] = 0x2D;
        assert_eq!(w.key(), Some(k));
    }

    #[test]
    fn a_kept_object_is_given_until_the_epoch_moves() {
        let state = State::new();
        let mut w = World::new();
        let mut cache = Cache::new();
        let calls = Cell::new(0);
        assert_eq!(lookups(&state, &w, &mut cache, 0, 0x7000, &calls), 0x7000);
        assert_eq!(lookups(&state, &w, &mut cache, 0, 0x9999, &calls), 0x7000);
        assert_eq!(calls.get(), 1);
        assert_eq!(lookups(&state, &w, &mut cache, 1, 0x9999, &calls), 0x9999);
        assert_eq!(calls.get(), 2);
        state.next_epoch();
        assert_eq!(lookups(&state, &w, &mut cache, 0, 0x7100, &calls), 0x7100);
        assert_eq!(lookups(&state, &w, &mut cache, 0, 0x9999, &calls), 0x7100);
        w.main[1] = 0;
        assert_eq!(lookups(&state, &w, &mut cache, 0, 0x9999, &calls), 0x9999);
        w.main[1] = 0x1000;
        assert_eq!(lookups(&state, &w, &mut cache, 0, 0x7300, &calls), 0x7300);
    }

    #[test]
    fn verify_gives_the_title_s_and_counts_what_differs() {
        let state = State::new();
        state.verify.store(true, Ordering::Relaxed);
        let w = World::new();
        let mut cache = Cache::new();
        let calls = Cell::new(0);
        assert_eq!(lookups(&state, &w, &mut cache, 0, 0x7000, &calls), 0x7000);
        assert_eq!(lookups(&state, &w, &mut cache, 0, 0x7000, &calls), 0x7000);
        assert_eq!(lookups(&state, &w, &mut cache, 0, 0x7001, &calls), 0x7001);
        assert_eq!(calls.get(), 3);
        assert_eq!((state.checked.load(Ordering::Relaxed), state.differed.load(Ordering::Relaxed)), (2, 1));
    }
}
