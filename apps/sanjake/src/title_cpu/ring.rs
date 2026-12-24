//! `SANJAKE_TITLE_JOB_RING`: replaces both 32-bit `div` instructions in the
//! title's job-dependency ring cursor CAS loop (`+0x55AE4B0`, build 1.0.2.1;
//! ported from Clancy 2.0) with fast compare-wrap code, falling back to `div`
//! for out-of-range cursors or zero size.
//!
//! On by default; `SANJAKE_TITLE_JOB_RING=0` leaves the title's divisions.

pub(super) const SWITCH: &str = "SANJAKE_TITLE_JOB_RING";

/// The two divisions: where, the bytes (`xor edx, edx; lea eax, [x+1]; div
/// esi`) and the register `x` holds the cursor in (its number in ModRM).
pub(super) const SITES: [(usize, &[u8], u8); 2] = [
    (0x55A_E4C9, &[0x31, 0xD2, 0x41, 0x8D, 0x40, 0x01, 0xF7, 0xF6], 8), // x = r8d
    (0x55A_E562, &[0x31, 0xD2, 0x8D, 0x41, 0x01, 0xF7, 0xF6], 1),       // x = ecx
];

/// What follows each: `mov eax, x` (EAX written before it is read) and the
/// exchange.
const AFTER: [(usize, &[u8]); 2] = [
    (0x55A_E4D1, &[0x44, 0x89, 0xC0, 0x66, 0xF0, 0x0F, 0xB1]),
    (0x55A_E569, &[0x89, 0xC8, 0x66, 0xF0, 0x0F, 0xB1]),
];

/// `lea edx, [x+1]`.
fn lea_next(x: u8) -> Vec<u8> {
    let modrm = 0x50 | (x & 7);
    if x >= 8 { vec![0x41, 0x8D, modrm, 0x01] } else { vec![0x8D, modrm, 0x01] }
}

/// Fast compare-wrap stub matching `div esi` outputs (`EDX` remainder, `EAX`
/// quotient) with exact fallback to `div esi` for any cursor past `size` or
/// `size == 0`.
pub(super) fn stub(x: u8, at: usize, back: usize) -> Vec<u8> {
    let mut c = lea_next(x);
    c.extend([0x31, 0xC0, 0x39, 0xF2]); // xor eax, eax; cmp edx, esi
    let jb = c.len();
    c.extend([0x72, 0x00, 0x75, 0x00]); // jb back; jne divide
    c.extend([0xFF, 0xC0, 0x31, 0xD2, 0xEB, 0x00]); // inc eax; xor edx, edx; jmp back
    let jmp = c.len() - 2;
    let divide = c.len();
    c.extend([0x89, 0xD0, 0x31, 0xD2, 0xF7, 0xF6]); // mov eax, edx; xor edx, edx; div esi
    let out = c.len();
    let d = i32::try_from(back as i64 - (at + out + 5) as i64).expect("within a 32-bit jump");
    c.push(0xE9);
    c.extend(d.to_le_bytes());
    c[jb + 1] = (out - (jb + 2)) as u8;
    c[jb + 3] = (divide - (jb + 4)) as u8;
    c[jmp + 1] = (out - (jmp + 2)) as u8;
    c
}

/// Places both stubs, or neither.
///
/// # Safety
/// The image of build 1.0.2.1 is mapped at `base` and no title code runs yet.
pub(super) unsafe fn install(base: usize) -> Result<(), String> {
    for (rva, bytes) in SITES.iter().map(|&(r, b, _)| (r, b)).chain(AFTER) {
        // SAFETY: inside the mapped image, by contract.
        if !unsafe { super::holds(base, rva, bytes) } {
            return Err(format!("title+{rva:#x} is not the code read"));
        }
    }
    let mut placed = Vec::new();
    for &(rva, old, x) in &SITES {
        let back = base + rva + old.len();
        // SAFETY: whole instructions compared above, entered only at their
        // first byte; no title code runs yet.
        match unsafe { sanjake_loader::jump_stub(base + rva, old, |at| stub(x, at, back)) } {
            Ok(_) => placed.push((rva, old)),
            Err(e) => {
                for (rva, old) in placed {
                    let mut now = vec![0u8; old.len()];
                    // SAFETY: the jump just written over `old`, restored.
                    unsafe { std::ptr::copy_nonoverlapping((base + rva) as *const u8, now.as_mut_ptr(), old.len()) };
                    let _ = unsafe { sanjake_loader::patch(base + rva, &now, old) };
                }
                return Err(format!("title+{rva:#x}: {e}"));
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_stub_is_whole_and_goes_back_once() {
        for &(rva, old, x) in &SITES {
            let at = 0x7FF0_0000_0000usize;
            let back = at - 0x1000 + rva % 0x100 + old.len();
            let code = stub(x, at, back);
            let all: Vec<iced_x86::Instruction> =
                iced_x86::Decoder::with_ip(64, &code, at as u64, 0).into_iter().collect();
            assert_eq!(all.iter().map(|i| i.len()).sum::<usize>(), code.len());
            let out: Vec<u64> = all.iter().filter(|i| i.is_jmp_near()).map(|i| i.near_branch_target()).collect();
            assert_eq!(out, [back as u64]);
            for i in all.iter().filter(|i| i.is_jcc_short() || i.is_jmp_short()) {
                assert!(
                    (at as u64..(at + code.len()) as u64).contains(&i.near_branch_target()),
                    "{:#x}",
                    i.ip()
                );
            }
        }
    }
}
