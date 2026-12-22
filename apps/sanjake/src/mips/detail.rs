// Adapted from PengVIn 9293224, mips/residency.rs (GPL-3.0-or-later).
use super::*;

pub(super) const TOP: Function = Function {
    rva: 0x4DE_7DA0,
    entry: &[0x48, 0x83, 0xEC, 0x28, 0xB8, 0x0F, 0x08, 0, 0],
    rip_relative: &[],
};
pub(super) const READY: Function = Function {
    rva: 0x55C_C120,
    entry: &[0x48, 0x8B, 0x05, 0xE1, 0x1F, 0x67, 0x04],
    rip_relative: &[3],
};
static DROPS: [AtomicU8; 65536] = [const { AtomicU8::new(0) }; 65536];
static PENDING: LazyLock<Mutex<HashMap<usize, u8>>> = LazyLock::new(Default::default);

fn select(request: u32, drop: u8) -> u8 {
    if request >> 29 == 5 { drop } else { 0 }
}
fn limit(entries: u32, drop: u8) -> u32 {
    entries.wrapping_sub(1).min(3).saturating_sub(drop.into())
}
fn need(entries: u32, code: u8, drop: u8) -> u32 {
    let want = entries.min(u32::from(code) + 1);
    if drop == 0 {
        want
    } else {
        want.min(limit(entries, drop) + 1)
    }
}

pub(super) extern "system" fn top(request: u32) -> u32 {
    let t = at();
    // SAFETY: a live request indexes an eight-byte texinfo in the verified build.
    let (info, index) = unsafe {
        let row = get::<usize>(t.g(0x98D_4B40) + 8 * ((request >> 15) & 255) as usize);
        let info = row + 8 * (request & 0x7fff) as usize;
        (info, get::<u16>(info + 6))
    };
    let drop = select(request, sanjake_hle::cardmem::texture_drop() as u8);
    let mut map = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    if drop == 0 {
        map.remove(&info);
    } else {
        map.insert(info, drop);
    }
    if index != 0 {
        DROPS[index as usize].store(drop, Ordering::Release);
    }
    limit(t.class(info).entries(), drop)
}

pub(super) fn sync(info: usize, free: bool) {
    // SAFETY: called while the title owns the texinfo, before returning the slot.
    let index = unsafe { get::<u16>(info + 6) };
    let mut map = PENDING.lock().unwrap_or_else(|e| e.into_inner());
    if free {
        map.remove(&info);
    }
    if index != 0 {
        DROPS[index as usize].store(map.get(&info).copied().unwrap_or(0), Ordering::Release);
    }
}

pub(super) extern "system" fn ready(key: u32, index: u16, code: u8) -> u8 {
    let t = at();
    // SAFETY: the caller supplies a live slot in this build's 16-byte slot table.
    let slot = unsafe { Slot(get::<usize>(t.g(t.m.globals.slots)) + 16 * usize::from(index)) };
    let entries = Class(t.g(t.m.globals.classes) + 56 * (key as usize & 0xfff)).entries();
    let drop = DROPS[index as usize].load(Ordering::Acquire);
    u8::from(need(entries, code, drop) <= u32::from(slot.requested().min(slot.resident())))
}
#[test]
fn only_reduced_city_slots_cap_readiness() {
    for group in 0..8 {
        let d = select(group << 29, 2);
        assert_eq!(need(4, 3, d), if group == 5 { 2 } else { 4 });
    }
    assert_eq!(need(0, 255, 2), 0);
    assert_eq!(need(6, 255, 0), 6);
    assert_eq!(need(2, 0, 2), 1);
}
