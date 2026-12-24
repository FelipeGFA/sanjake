//! Values that do not depend on where they run, made once: in a compute
//! program that repeats much of its arithmetic in sibling branches (a cell
//! index and its bounds tests, made again on each way through a search tree),
//! every instruction whose value does not depend on where it runs and that
//! cannot trap is placed up, in the block that makes the last of its operands,
//! where [`REUSE`] makes the copies one, then down, in the lowest block that
//! dominates its readers, never into a loop, and not below a call that may
//! read it in another lane.
//!
//! For Radeon cards (`emit::shader_opt`): `CS_ScreenProbes_ActivateRays`
//! (39f0e9aeb156a61c) needed more registers than there are, and AMD's compiler
//! kept the rest in memory: 1.6 ms a frame became 133 on an RX 6600 XT
//! (skuza-oss/vodka #2073).
//! On an RX 7900 GRE it went from 0.72 ms to under 0.12 with it, the
//! frame 0.6 to 0.9 ms faster over eight alternated pairs, and wrote the same
//! (larpcity/larp #6046).
//!
//! Ported from larpcity/larp #6596 (conewaffler, 0c35161f and 115fc66f, via
//! vanya890; GPL-3.0-or-later), to this optimiser's merge walk.
//! Adapted from soothad's eldavier888/vodka@13e6cae via Neutralepflaume (#3586).

use super::{
    Bin, Cast, Const, Effect, FIXED, Module, Op, REUSE, Term, V,
    for_each_operand,
};

/// The least share of a program's instructions, in percent, that placing its
/// values must make one with another for the placement to be kept.
pub(super) const MIN_SHARE: usize = 20;

/// The least number of a program's instructions that placing its values must
/// make one with another for it to be kept. A calibration of the authors': six
/// smaller programs reach the share, had no registers in memory, and used
/// more of them with their values held over more of the program.
pub(super) const MIN_MERGED: usize = 3000;

const ACTIVATE_RAYS: u64 = 0x39f0_e9ae_b156_a61c;

use super::{TypeDef, FxHashMap, HashSet};

pub(super) fn irradiance_masks() -> bool {
    irradiance_masks_for(
        crate::emit::by_hash::current_hash(),
        crate::emit::host_is_amd_now(),
        crate::emit::lower::host_is_rdna2(),
    )
}

fn irradiance_masks_for(hash: u64, amd: bool, rdna2: bool) -> bool {
    amd && rdna2 && matches!(hash, 0xa53a_7977_fe76_2268 | 0x5a51_983c_7d66_607b)
}

impl Module {
    pub(super) fn is_counted_scalar(&self, id: u32) -> bool {
        match &self.types[self.insts[id as usize].ty.0 as usize] {
            TypeDef::Void => false,
            TypeDef::Struct(name, _) => name.as_deref() == Some("dx.types.Handle"),
            _ => true,
        }
    }

    pub(super) fn is_lane_mask(&self, i: u32) -> bool {
        let inst = &self.insts[i as usize];
        matches!(inst.op, Op::Bin(Bin::And | Bin::Or | Bin::Xor, ..))
            && matches!(self.types[inst.ty.0 as usize], TypeDef::Int(1))
    }

    fn peak_live_scalars(&self) -> usize {
        let tree = self.dominator_tree();
        let nb = self.blocks.len();
        let ni = self.insts.len();
        let mut def_blk = vec![usize::MAX; ni];
        for &b in &tree.order {
            for &id in self.blocks[b].phis.iter().chain(&self.blocks[b].body) {
                if self.is_counted_scalar(id) {
                    def_blk[id as usize] = b;
                }
            }
        }
        let mut cross_idx = vec![u32::MAX; ni];
        let mut n_cross = 0u32;
        let mut mark_cross = |id: u32| {
            if def_blk[id as usize] != usize::MAX && cross_idx[id as usize] == u32::MAX {
                cross_idx[id as usize] = n_cross;
                n_cross += 1;
            }
        };
        for &b in &tree.order {
            for &p in &self.blocks[b].phis {
                mark_cross(p);
                if let Op::Phi(incoming) = &self.insts[p as usize].op {
                    for &(v, _) in incoming {
                        if let V::Inst(u) = v {
                            mark_cross(u);
                        }
                    }
                }
            }
            for &id in &self.blocks[b].body {
                for_each_operand(&self.insts[id as usize].op, |v| {
                    if let V::Inst(u) = v
                        && def_blk[u as usize] != b
                    {
                        mark_cross(u);
                    }
                });
            }
            if let Some(Term::CondBr(V::Inst(u), _, _)) = self.blocks[b].term
                && def_blk[u as usize] != b
            {
                mark_cross(u);
            }
        }

        let words = (n_cross as usize).div_ceil(64);
        let mut blk_use = vec![0u64; nb * words];
        let mut blk_def = vec![0u64; nb * words];
        let mut blk_phi_def = vec![0u64; nb * words];
        let mut phi_edges: FxHashMap<(usize, usize), Vec<u32>> = FxHashMap::default();
        if words > 0 {
            for &b in &tree.order {
                let base = b * words;
                for &p in &self.blocks[b].phis {
                    let ci = cross_idx[p as usize];
                    if ci != u32::MAX {
                        blk_phi_def[base + (ci as usize) / 64] |= 1u64 << (ci & 63);
                    }
                    if let Op::Phi(incoming) = &self.insts[p as usize].op {
                        for &(v, from) in incoming {
                            if let V::Inst(u) = v {
                                let uci = cross_idx[u as usize];
                                if uci != u32::MAX {
                                    phi_edges.entry((from, b)).or_default().push(uci);
                                }
                            }
                        }
                    }
                }
                for &id in &self.blocks[b].body {
                    for_each_operand(&self.insts[id as usize].op, |v| {
                        if let V::Inst(u) = v {
                            let uci = cross_idx[u as usize];
                            if uci != u32::MAX {
                                let w = (uci as usize) / 64;
                                let bit = 1u64 << (uci & 63);
                                if (blk_def[base + w] | blk_phi_def[base + w]) & bit == 0 {
                                    blk_use[base + w] |= bit;
                                }
                            }
                        }
                    });
                    let ci = cross_idx[id as usize];
                    if ci != u32::MAX {
                        blk_def[base + (ci as usize) / 64] |= 1u64 << (ci & 63);
                    }
                }
                if let Some(Term::CondBr(V::Inst(u), _, _)) = self.blocks[b].term {
                    let uci = cross_idx[u as usize];
                    if uci != u32::MAX {
                        let w = (uci as usize) / 64;
                        let bit = 1u64 << (uci & 63);
                        if (blk_def[base + w] | blk_phi_def[base + w]) & bit == 0 {
                            blk_use[base + w] |= bit;
                        }
                    }
                }
            }
        }

        let mut live_in = vec![0u64; nb * words];
        let mut live_out = vec![0u64; nb * words];
        if words > 0 {
            let mut new_out = vec![0u64; words];
            for _ in 0..16 {
                let mut changed = false;
                for &b in tree.order.iter().rev() {
                    new_out.fill(0);
                    let mut succ_buf = [0usize; 2];
                    let n_succ = match self.blocks[b].term {
                        Some(Term::Br(t)) => {
                            succ_buf[0] = t;
                            1
                        }
                        Some(Term::CondBr(_, t, f)) => {
                            succ_buf[0] = t;
                            succ_buf[1] = f;
                            if t == f { 1 } else { 2 }
                        }
                        _ => 0,
                    };
                    for &s in &succ_buf[..n_succ] {
                        let sb = s * words;
                        for w in 0..words {
                            new_out[w] |= live_in[sb + w] & !blk_phi_def[sb + w];
                        }
                        if let Some(edge_vals) = phi_edges.get(&(b, s)) {
                            for &uci in edge_vals {
                                new_out[(uci as usize) / 64] |= 1u64 << (uci & 63);
                            }
                        }
                    }
                    let bb = b * words;
                    for w in 0..words {
                        let o = new_out[w];
                        let i_val = blk_use[bb + w] | (o & !blk_def[bb + w]) | blk_phi_def[bb + w];
                        if o != live_out[bb + w] || i_val != live_in[bb + w] {
                            live_out[bb + w] = o;
                            live_in[bb + w] = i_val;
                            changed = true;
                        }
                    }
                }
                if !changed {
                    break;
                }
            }
        }

        let effects = self.effects();
        let mut peak = 0usize;
        let mut live_cross = vec![0u64; words];
        let mut live_local: HashSet<u32> = HashSet::new();
        for &b in &tree.order {
            let mut cross_cnt = 0usize;
            if words > 0 {
                let bb = b * words;
                for w in 0..words {
                    live_cross[w] = live_out[bb + w];
                    cross_cnt += live_cross[w].count_ones() as usize;
                }
            }
            live_local.clear();
            if let Some(Term::CondBr(V::Inst(u), _, _)) = self.blocks[b].term
                && def_blk[u as usize] != usize::MAX
            {
                let ci = cross_idx[u as usize];
                if ci != u32::MAX {
                    let w = (ci as usize) / 64;
                    let bit = 1u64 << (ci & 63);
                    if live_cross[w] & bit == 0 {
                        live_cross[w] |= bit;
                        cross_cnt += 1;
                    }
                } else {
                    live_local.insert(u);
                }
            }
            let mut b_peak = cross_cnt + live_local.len();
            for &id in self.blocks[b].body.iter().rev() {
                let mut was_live = false;
                if def_blk[id as usize] != usize::MAX {
                    let ci = cross_idx[id as usize];
                    if ci != u32::MAX {
                        let w = (ci as usize) / 64;
                        let bit = 1u64 << (ci & 63);
                        if live_cross[w] & bit != 0 {
                            live_cross[w] &= !bit;
                            cross_cnt -= 1;
                            was_live = true;
                        }
                    } else if live_local.remove(&id) {
                        was_live = true;
                    }
                }
                if !was_live && !self.has_effect(&effects, id) {
                    continue;
                }
                for_each_operand(&self.insts[id as usize].op, |v| {
                    if let V::Inst(u) = v
                        && def_blk[u as usize] != usize::MAX
                    {
                        let ci = cross_idx[u as usize];
                        if ci != u32::MAX {
                            let w = (ci as usize) / 64;
                            let bit = 1u64 << (ci & 63);
                            if live_cross[w] & bit == 0 {
                                live_cross[w] |= bit;
                                cross_cnt += 1;
                            }
                        } else {
                            live_local.insert(u);
                        }
                    }
                });
                b_peak = b_peak.max(cross_cnt + live_local.len());
            }
            peak = peak.max(b_peak);
        }
        peak
    }


    /// Whether instruction `i` gives the same value wherever it runs and
    /// cannot trap there: arithmetic but integer division and remainder (a
    /// divisor a branch kept from zero would no longer be), compares,
    /// selects, field extracts, casts but a float to integer one (not
    /// defined out of range, so it stays behind the branch that guards it)
    /// and the math calls [`Self::is_speculatable_pure_call`] takes. No
    /// memory, no handle, no wave operation, no derivative. A shift by the
    /// width or more has no defined result but does not trap, and each
    /// reader reads it where it read it before.
    fn placeable(&self, effects: &[Effect], i: u32) -> bool {
        if self.class(effects, i) != Effect::Pure {
            return false;
        }
        match &self.insts[i as usize].op {
            Op::Bin(b, ..) => !matches!(b, Bin::UDiv | Bin::SDiv | Bin::URem),
            Op::Cast(c, _) => !matches!(c, Cast::FpToUi | Cast::FpToSi),
            Op::Cmp(..) | Op::Select(..) | Op::Extract(..) => true,
            Op::Call(f, args) => {
                let full = self.funcs[*f as usize].name.as_str();
                full.strip_prefix("dx.op.")
                    .is_some_and(|name| self.is_speculatable_pure_call(name, args))
            }
            _ => false,
        }
    }

    /// Whether a `dx.op.*` call is arithmetic on its arguments alone, safe to
    /// run where the program did not: no resource, input, memory or other
    /// lane, and no trap on any bits.
    fn is_speculatable_pure_call(&self, name: &str, args: &[V]) -> bool {
        let opcode = match args.first() {
            Some(&V::Const(c)) => match self.consts.get(c as usize) {
                Some((_, Const::Int(op))) => Some(*op),
                _ => None,
            },
            _ => None,
        };
        match name.split('.').next().unwrap_or(name) {
            // (the derivatives, 83 to 86, read the lanes beside)
            "unary" => matches!(opcode, Some(6..=30)),
            // FMax, FMin, IMax, IMin, UMax, UMin
            "binary" => matches!(opcode, Some(35..=40)),
            "unaryBits" | "tertiary" | "quaternary" | "isSpecialFloat" | "legacyF16ToF32"
            | "legacyF32ToF16" | "bitcastI16toF16" | "bitcastF16toI16" | "makeDouble"
            | "splitDouble" | "dot2AddHalf" | "dot2" | "dot3" | "dot4" => true,
            _ => false,
        }
    }

    /// Whether the call of `f` reads each operand in the lane that runs it
    /// and in no other, so that an operand may be made in the call's own
    /// block: the math calls of [`Self::is_speculatable_pure_call`], the
    /// reads and writes of memory and of textures at a place or an
    /// explicit level, handles, ray queries, and the wave operations over
    /// the lanes that run the call. Any other call is taken to read other
    /// lanes: a read of a named lane or of the quad, a sample or a level
    /// of detail that takes derivatives, a derivative, and every call not
    /// named here.
    fn reads_own_lane(&self, f: u32, args: &[V]) -> bool {
        let Some(name) = self.funcs[f as usize].name.strip_prefix("dx.op.") else {
            return false;
        };
        if self.is_speculatable_pure_call(name, args) {
            return true;
        }
        let base = name.split('.').next().unwrap_or(name);
        matches!(
            base,
            "bufferLoad"
                | "bufferStore"
                | "rawBufferLoad"
                | "rawBufferStore"
                | "textureLoad"
                | "textureStore"
                | "textureGather"
                | "textureGatherCmp"
                | "sampleLevel"
                | "sampleGrad"
                | "sampleCmpLevelZero"
                | "sampleCmpLevel"
                | "getDimensions"
                | "cbufferLoadLegacy"
                | "createHandle"
                | "createHandleFromHeap"
                | "createHandleFromBinding"
                | "annotateHandle"
                | "atomicBinOp"
                | "atomicCompareExchange"
                | "waveReadLaneFirst"
                | "waveActiveOp"
                | "waveActiveBit"
                | "waveActiveAllEqual"
                | "waveActiveBallot"
                | "waveAllTrue"
                | "waveAnyTrue"
                | "waveAllOp"
                | "wavePrefixOp"
                | "allocateRayQuery"
                | "barrier"
        ) || base.starts_with("rayQuery_")
    }

    /// How many instructions have an effect or are read by one that has,
    /// transitively: what dead-code elimination keeps. The module is left as
    /// it was.
    fn live_count(&mut self) -> usize {
        let saved = (self.insts.clone(), self.blocks.clone());
        let effects = self.effects();
        self.drop_dead_insts(&effects);
        let count = self.blocks.iter().map(|b| b.body.len()).sum();
        (self.insts, self.blocks) = saved;
        count
    }

    /// [`Self::place_values`] and the merge that follows it, kept only where
    /// they make at least `least_share` percent ([`MIN_SHARE`]) of the program's instructions
    /// one with another, and at least `least_merged` of them ([`MIN_MERGED`]).
    /// A program below either is put back as it was (instructions, blocks and
    /// constants are all that changes up to there). Returns whether the module changed.
    pub(super) fn place_shared_values(
        &mut self,
        passes: u32,
        least_merged: usize,
        least_share: usize,
    ) -> bool {
        if passes & REUSE == 0 || self.blocks.len() < 2 {
            return false;
        }
        if irradiance_masks() {
            return false;
        }
        // Even if every instruction were live, a smaller program cannot
        // reach the threshold. Avoid cloning it for the exact count.
        if self.blocks.iter().map(|b| b.body.len()).sum::<usize>() < least_merged {
            return false;
        }
        let before = self.live_count();
        if before < least_merged {
            return false;
        }
        let saved = (self.insts.clone(), self.blocks.clone());
        let constants = self.consts.len();
        let activate = crate::emit::by_hash::current_hash() == ACTIVATE_RAYS;
        let local = !activate && crate::emit::lower::host_is_rdna2();
        let peak = (!activate).then(|| self.peak_live_scalars());
        if !self.place_values(passes, local) {
            return false;
        }
        self.merge_scoped(passes & (REUSE | FIXED), local);
        let merged = before.saturating_sub(self.live_count());
        if merged >= least_merged && merged * 100 >= before * least_share {
            self.merge_scoped(passes, local);
            if peak.is_none_or(|before| self.peak_live_scalars() <= before) {
                return true;
            }
        }
        (self.insts, self.blocks) = saved;
        for made in self.consts.drain(constants..) {
            self.const_ids.remove(&made);
        }
        false
    }

    /// Places every [`Self::placeable`] instruction once, between its
    /// operands and its readers. First up, to the block that makes the
    /// last of its operands (never into a loop it was not in): the same
    /// arithmetic made again in sibling branches then stands in one block,
    /// and the merge makes it one value. Then down, to the lowest block
    /// that dominates every reader, or the one above that in the fewest
    /// loops (never into a loop the upper place was not in): a value one
    /// branch reads is made in that branch and crosses no other block.
    /// What a call reads does not go down unless the call is known to
    /// read its operands in its own lane alone ([`Self::reads_own_lane`]):
    /// a read of another lane (`waveReadLaneAt`, the quad reads) and a
    /// call that takes a derivative of its operand (`sample`,
    /// `sampleCmp`, `calculateLOD`, the derivatives) read it in lanes
    /// that may not run the reader's block, and those have the value only
    /// where every lane made it.
    ///
    /// Exact: only moves, of instructions whose value does not depend on
    /// where they run and that cannot trap; each stays below its operands
    /// and above its readers, so every reader gets the value it got.
    /// After C. Click, "Global code motion / global value numbering"
    /// (PLDI 1995). Returns whether anything moved.
    fn place_values(&mut self, passes: u32, local: bool) -> bool {
        let effects = self.effects();
        let n = self.blocks.len();
        let tree = self.dominator_tree();
        // Per block: the natural loops it is in, one bit each.
        let mut loops = vec![0u64; n];
        let mut count = 0u32;
        for &h in &tree.order {
            let mut stack: Vec<usize> = tree.preds[h]
                .iter()
                .copied()
                .filter(|&p| Self::dominates(&tree.idom, h, p))
                .collect();
            if stack.is_empty() {
                continue;
            }
            if count == u64::BITS {
                return false;
            }
            let bit = 1u64 << count;
            count += 1;
            loops[h] |= bit;
            while let Some(b) = stack.pop() {
                if loops[b] & bit == 0 {
                    loops[b] |= bit;
                    stack.extend(&tree.preds[b]);
                }
            }
        }
        // Of the instructions that stand in a block: one dropped before may
        // name a function that is gone.
        let mut placeable = vec![false; self.insts.len()];
        for &b in &tree.order {
            for &i in &self.blocks[b].body {
                placeable[i as usize] = self.placeable(&effects, i) && !(local && self.is_lane_mask(i));
            }
        }
        let block_of = |m: &Self| {
            let mut def_block = vec![usize::MAX; m.insts.len()];
            for &b in &tree.order {
                for &i in m.blocks[b].phis.iter().chain(&m.blocks[b].body) {
                    def_block[i as usize] = b;
                }
            }
            def_block
        };
        // Up: to the block of the operand made last.
        let mut def_block = block_of(self);
        let mut changed = false;
        for &b in &tree.order[1..] {
            let body = std::mem::take(&mut self.blocks[b].body);
            let mut keep = Vec::with_capacity(body.len());
            for i in body {
                let mut target = None::<usize>;
                let mut ok = placeable[i as usize];
                if ok {
                    for_each_operand(&self.insts[i as usize].op, |v| {
                        if let V::Inst(d) = v {
                            let db = def_block[d as usize];
                            if db == usize::MAX {
                                ok = false;
                            } else if target.is_none_or(|t| tree.depth[db] > tree.depth[t]) {
                                target = Some(db);
                            }
                        }
                    });
                }
                match target {
                    Some(to) if ok && to != b && loops[to] & !loops[b] == 0 => {
                        def_block[i as usize] = to;
                        // After everything there: its operands, and what
                        // moved up before it.
                        self.blocks[to].body.push(i);
                        changed = true;
                    }
                    _ => keep.push(i),
                }
            }
            self.blocks[b].body = keep;
        }
        // Equal instructions that now stand in one block, or one above the
        // other, are one.
        if changed {
            self.merge_scoped(passes & (REUSE | FIXED), local);
        }
        // Down: per instruction, the instructions that read it, and the
        // blocks that read it at their end (a branch, or a join of a block
        // below).
        let mut def_block = block_of(self);
        let mut readers: Vec<Vec<u32>> = vec![Vec::new(); self.insts.len()];
        let mut ends: Vec<Vec<usize>> = vec![Vec::new(); self.insts.len()];
        let mut stays = vec![false; self.insts.len()];
        for &b in &tree.order {
            for &p in &self.blocks[b].phis {
                if let Op::Phi(incoming) = &self.insts[p as usize].op {
                    for &(v, from) in incoming {
                        if let V::Inst(d) = v {
                            ends[d as usize].push(from);
                        }
                    }
                }
            }
            for &i in &self.blocks[b].body {
                let across = matches!(&self.insts[i as usize].op, Op::Call(f, args)
                    if !self.reads_own_lane(*f, args));
                for_each_operand(&self.insts[i as usize].op, |v| {
                    if let V::Inst(d) = v {
                        readers[d as usize].push(i);
                        if across {
                            stays[d as usize] = true;
                        }
                    }
                });
            }
            if let Some(Term::CondBr(V::Inst(c), ..)) = self.blocks[b].term {
                ends[c as usize].push(b);
            }
        }
        // Blocks from the bottom, instructions from the end: a reader has
        // its new place before what it reads looks for its own.
        for &b in tree.order.iter().rev() {
            let body = std::mem::take(&mut self.blocks[b].body);
            let mut keep = Vec::with_capacity(body.len());
            for &i in body.iter().rev() {
                let mut low = None::<usize>;
                // (an instruction the merge made is not looked at)
                let mut ok = placeable.get(i as usize) == Some(&true) && !stays[i as usize];
                if ok {
                    let read_in = readers[i as usize].iter().map(|&r| def_block[r as usize]);
                    for u in ends[i as usize].iter().copied().chain(read_in) {
                        if u == usize::MAX || tree.idom[u] == usize::MAX {
                            ok = false;
                            break;
                        }
                        low = Some(low.map_or(u, |l| tree.common(l, u)));
                    }
                }
                let Some(low) = low.filter(|_| ok) else {
                    keep.push(i);
                    continue;
                };
                // From there up to the old place: the lowest block in the
                // fewest loops.
                let (mut best, mut at) = (low, low);
                while at != b {
                    let up = tree.idom[at];
                    if up == at {
                        // The old place is not above the readers: it stays.
                        best = b;
                        break;
                    }
                    at = up;
                    if loops[at].count_ones() < loops[best].count_ones() {
                        best = at;
                    }
                }
                if best == b || loops[best] & !loops[b] != 0 {
                    keep.push(i);
                } else {
                    def_block[i as usize] = best;
                    // That block is done: the value goes first there,
                    // before its readers and before the readers that came
                    // down ahead of it.
                    self.blocks[best].body.insert(0, i);
                    changed = true;
                }
            }
            keep.reverse();
            self.blocks[b].body = keep;
        }
        changed
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::super::pr3145_tests::{Kit, kit};
    use super::super::{MODULE, pred};
    use super::*;

    /// The block whose body holds `v` (`usize::MAX`: none).
    fn values_block_of(m: &Module, v: V) -> usize {
        let V::Inst(id) = v else { return usize::MAX };
        (0..m.blocks.len())
            .find(|&b| m.blocks[b].body.contains(&id))
            .unwrap_or(usize::MAX)
    }

    /// `m` after [`Module::place_values`] and the merge that follows
    /// it, whatever share of it they make one.
    fn values_placed(mut m: Module) -> Module {

        m.place_values(REUSE, false);
        m.merge(REUSE);
        let effects = m.effects();
        m.drop_dead_insts(&effects);
        m
    }

    /// Runs `m` from its entry with every load reading `input`, and gives
    /// what the stores wrote, in order. Integer code only; a value read
    /// before it is made and a division by zero panic.
    fn values_run(m: &Module, input: u32) -> Vec<u32> {
        let mut val: HashMap<u32, u32> = HashMap::new();
        let mut stored = Vec::new();
        let (mut at, mut from) = (0usize, usize::MAX);
        for _ in 0..10_000 {
            let get = |val: &HashMap<u32, u32>, v: V| match v {
                V::Inst(i) => *val
                    .get(&i)
                    .unwrap_or_else(|| panic!("%{i} read before it was made")),
                _ => m.int_value(v).expect("an integer constant") as u32,
            };
            let joined: Vec<(u32, u32)> = m.blocks[at]
                .phis
                .iter()
                .map(|&p| {
                    let Op::Phi(incoming) = &m.insts[p as usize].op else {
                        panic!("a join")
                    };
                    let way = incoming
                        .iter()
                        .find(|x| x.1 == from)
                        .expect("a value for the way in");
                    (p, get(&val, way.0))
                })
                .collect();
            val.extend(joined);
            for &i in &m.blocks[at].body {
                let r = match &m.insts[i as usize].op {
                    Op::Load(_) => input,
                    Op::Store(_, v) => {
                        stored.push(get(&val, *v));
                        continue;
                    }
                    Op::Bin(op, a, b) => {
                        let (a, b) = (get(&val, *a), get(&val, *b));
                        match op {
                            Bin::Add => a.wrapping_add(b),
                            Bin::Mul => a.wrapping_mul(b),
                            Bin::And => a & b,
                            Bin::Or => a | b,
                            Bin::Xor => a ^ b,
                            Bin::UDiv => a.checked_div(b).expect("a division by zero ran"),
                            other => panic!("not evaluated: {other:?}"),
                        }
                    }
                    Op::Cmp(p, a, b) => {
                        let (a, b) = (get(&val, *a), get(&val, *b));
                        u32::from(match *p {
                            pred::NE => a != b,
                            pred::EQ => a == b,
                            pred::IUGT => a > b,
                            pred::IULT => a < b,
                            other => panic!("predicate {other}"),
                        })
                    }
                    other => panic!("not evaluated: {other:?}"),
                };
                val.insert(i, r);
            }
            from = at;
            at = match m.blocks[at].term {
                Some(Term::Br(t)) => t,
                Some(Term::CondBr(c, t, f)) => {
                    if get(&val, c) != 0 {
                        t
                    } else {
                        f
                    }
                }
                _ => return stored,
            };
        }
        panic!("the module did not end");
    }

    struct ValuesTree {
        m: Module,
        /// `x + 1` in the two siblings.
        plus: [V; 2],
        /// The product of the loop's count one sibling alone reads.
        product: V,
        /// The division one sibling guards.
        quotient: V,
        /// What the latch makes of values from before the loop.
        before_loop: V,
        /// What the latch makes of the loop's count.
        in_loop: V,
        blocks: [usize; 7],
    }

    /// A search tree in a loop, as the console code has it. The entry reads
    /// `x`; the header counts `i` to 3; `test` makes a product of `i` that
    /// only `left` reads and branches on `x`'s low bit; `left` and `right`
    /// each make `x + 1` again (and `wide` more times a sum `x + 2`,
    /// `x + 3`, ... and its square, which they store), and `right`
    /// divides by `x` (it runs only where `x`
    /// is odd, so not zero); the latch stores what they joined plus a sum
    /// of `x` made in the loop; the exit stores `i`.
    fn values_tree(wide: u32) -> ValuesTree {
        let mut k = kit();
        let i32t = k.m.int(32);
        let ptr = k.m.global("varying", i32t, 3);
        let entry = k.b;
        let [header, test, left, right, latch, exit] = [(); 6].map(|()| k.m.new_block());
        let (zero, one, three, seven) = (k.m.i32(0), k.m.i32(1), k.m.i32(3), k.m.i32(7));
        let x = k.m.load(entry, ptr);
        k.m.terminate(entry, Term::Br(header));
        let i = k.m.phi(header, i32t);
        let more = k.m.cmp(header, pred::IULT, i, three);
        k.m.terminate(header, Term::CondBr(more, test, exit));
        let product = k.m.bin(test, Bin::Mul, i, seven);
        let low = k.m.bin(test, Bin::And, x, one);
        let odd = k.m.cmp(test, pred::NE, low, zero);
        k.m.terminate(test, Term::CondBr(odd, right, left));
        let side = |k: &mut Kit, b: usize| {
            let plus = k.m.bin(b, Bin::Add, x, one);
            for n in 0..wide {
                let step = k.m.i32(2 + n);
                let more = k.m.bin(b, Bin::Add, x, step);
                let twice = k.m.bin(b, Bin::Mul, more, more);
                k.m.store(b, ptr, twice);
            }
            plus
        };
        let plus_l = side(&mut k, left);
        let sum_l = k.m.bin(left, Bin::Add, plus_l, product);
        k.m.terminate(left, Term::Br(latch));
        let plus_r = side(&mut k, right);
        let quotient = k.m.bin(right, Bin::UDiv, seven, x);
        let sum_r = k.m.bin(right, Bin::Add, plus_r, quotient);
        k.m.terminate(right, Term::Br(latch));
        let joined = k.m.phi(latch, i32t);
        k.m.set_phi(joined, vec![(sum_l, left), (sum_r, right)]);
        let before_loop = k.m.bin(latch, Bin::Xor, x, three);
        let in_loop = k.m.bin(latch, Bin::Add, before_loop, i);
        let out = k.m.bin(latch, Bin::Add, joined, in_loop);
        k.m.store(latch, ptr, out);
        let next = k.m.bin(latch, Bin::Add, i, one);
        k.m.terminate(latch, Term::Br(header));
        k.m.set_phi(i, vec![(zero, entry), (next, latch)]);
        k.m.store(exit, ptr, i);
        k.m.terminate(exit, Term::Ret);
        ValuesTree {
            m: k.m,
            plus: [plus_l, plus_r],
            product,
            quotient,
            before_loop,
            in_loop,
            blocks: [entry, header, test, left, right, latch, exit],
        }
    }

    /// The `x + 1` both siblings make becomes one instruction above the
    /// loop its operand is outside of; the product one sibling reads goes
    /// down into it; a division stays behind its branch; what reads only
    /// values from before the loop is made before the loop and does not go
    /// back into it; what reads the loop's count stays in the loop.
    #[test]
    fn values_are_placed_once_between_their_operands_and_their_readers() {
        let t = values_tree(0);
        let [entry, _header, _test, left, right, latch, _exit] = t.blocks;
        let m = values_placed(t.m);
        let made: Vec<usize> = t
            .plus
            .iter()
            .map(|&v| values_block_of(&m, v))
            .filter(|&b| b != usize::MAX)
            .collect();
        assert_eq!(made, [entry], "one x + 1, above the loop");
        assert_eq!(
            values_block_of(&m, t.product),
            left,
            "read by one sibling: made there"
        );
        assert_eq!(
            values_block_of(&m, t.quotient),
            right,
            "a division stays behind its branch"
        );
        assert_eq!(
            values_block_of(&m, t.before_loop),
            entry,
            "not back into the loop"
        );
        assert_eq!(
            values_block_of(&m, t.in_loop),
            latch,
            "reads the loop's count"
        );
        m.write();
    }

    /// Placement is exact: for every input the stores write what they
    /// wrote without it. The division by `x` never runs where `x` is even
    /// (zero included), and no value is read before it is made.
    #[test]
    fn value_placement_stores_what_the_module_stored() {
        for wide in [0, 6] {
            let plain = values_tree(wide).m;
            let placed = values_placed(values_tree(wide).m);
            for input in (0..64).chain([u32::MAX, u32::MAX - 1, 0x8000_0000, 12345]) {
                let want = values_run(&plain, input);
                assert_eq!(
                    want.len(),
                    4 + 3 * wide as usize,
                    "three rounds and the exit"
                );
                assert_eq!(
                    values_run(&placed, input),
                    want,
                    "input {input}, wide {wide}"
                );
            }
        }
    }
    #[test]
    fn local_mask_placement_prevents_both_motion_and_reuse_across_blocks() {
        for scope in [true, false] {
            let Kit { mut m, b, .. } = kit();
            let ty = m.int(32);
            let ptr = m.global("input", ty, 3);
            let x = m.load(b, ptr);
            let (zero, one) = (m.i32(0), m.i32(1));
            let p = m.cmp(b, pred::EQ, x, zero);
            let q = m.cmp(b, pred::IUGT, x, one);
            let branch = m.bin(b, Bin::Or, p, q);
            let arms = [m.new_block(), m.new_block()];
            m.terminate(b, Term::CondBr(branch, arms[0], arms[1]));
            let masks = arms.map(|arm| {
                let duplicate = m.bin(arm, Bin::Or, p, q);
                let sibling = m.bin(arm, Bin::And, p, q);
                let sum = m.bin(arm, Bin::Add, x, one);
                let a = m.select(arm, duplicate, sum, x);
                let z = m.select(arm, sibling, a, zero);
                m.store(arm, ptr, z);
                m.terminate(arm, Term::Ret);
                [duplicate, sibling]
            });
            assert!(m.place_values(REUSE, scope));
            m.merge_scoped(REUSE, scope);
            let effects = m.effects();
            m.drop_dead_insts(&effects);
            for (arm, pair) in arms.into_iter().zip(masks) {
                for mask in pair {
                    assert_eq!(values_block_of(&m, mask) == arm, scope);
                }
            }
        }
    }

    fn shared_sum() -> Module {
        let mut k = kit();
        let ty = k.m.int(32);
        let ptr = k.m.global("varying", ty, 3);
        let x = k.m.load(k.b, ptr);
        let zero = k.m.i32(0);
        let one = k.m.i32(1);
        let cond = k.m.cmp(k.b, pred::NE, x, zero);
        let [left, right] = [(); 2].map(|()| k.m.new_block());
        k.m.terminate(k.b, Term::CondBr(cond, left, right));
        for b in [left, right] {
            let sum = k.m.bin(b, Bin::Add, x, one);
            k.m.store(b, ptr, sum);
            k.m.terminate(b, Term::Ret);
        }
        k.m
    }

    #[test]
    fn placement_accepts_equal_pressure_only_with_enough_sharing() {
        // One of six instructions saved, with x replaced by x + 1 at the branch.
        for (least, share, keep) in [(1, 16, true), (2, 0, false), (1, 17, false)] {
            let mut m = shared_sum();
            let peak = m.peak_live_scalars();
            assert_eq!(m.place_shared_values(MODULE, least, share), keep);
            assert_eq!(m.peak_live_scalars(), peak);
            for x in [0, 1, u32::MAX] {
                assert_eq!(values_run(&m, x), values_run(&shared_sum(), x));
            }
            assert_eq!(m.write() != shared_sum().write(), keep);
        }
    }

    #[test]
    fn lifting_many_sums_across_a_loop_rolls_back_even_with_enough_sharing() {
        let mut m = values_tree(40).m;
        let mut trial = values_placed(values_tree(40).m);
        let before = m.live_count();
        let merged = before - trial.live_count();
        assert!(merged >= 40 && merged * 100 >= before * MIN_SHARE);
        assert!(trial.peak_live_scalars() > m.peak_live_scalars());
        let _hash = crate::emit::by_hash::enter_hash(ACTIVATE_RAYS ^ 1);
        assert!(!m.place_shared_values(MODULE, 40, MIN_SHARE));
        assert_eq!(m.write(), values_tree(40).m.write());
        let _measured = crate::emit::by_hash::enter_hash(ACTIVATE_RAYS);
        assert!(!m.place_shared_values(MODULE, MIN_MERGED, MIN_SHARE));
        assert!(m.place_shared_values(MODULE, 40, MIN_SHARE));
        assert_eq!(m.peak_live_scalars(), trial.peak_live_scalars());
    }

    #[test]
    fn irradiance_masks_only_for_rdna2_irradiance_cache() {
        for hash in [0xa53a_7977_fe76_2268, 0x5a51_983c_7d66_607b] {
            assert!(irradiance_masks_for(hash, true, true));
            assert!(!irradiance_masks_for(hash, true, false));
            assert!(!irradiance_masks_for(hash, false, true));
            assert!(!irradiance_masks_for(hash, false, false));
            assert!(!irradiance_masks_for(hash ^ 1, true, true));
        }
    }
}
