//! PengVIn 9293224 reuse-distance estimate, restricted to file-backed reads.
//! No payloads are retained. Distances count destination bytes, not unique LRU bytes.
use super::{BCPACK, QueuedRequest, Served, ZLIB};
use std::{
    collections::HashMap,
    sync::{LazyLock, Mutex},
    time::Instant,
};

const KEEPS: [u64; 4] = [128, 512, 1024, 2048];
const LIMIT: usize = 131072;

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Key {
    generation: u64,
    offset: u64,
    source: u32,
    destination: u32,
    intermediate: u32,
    options: u64,
}

#[derive(Default, Debug)]
struct Counts {
    requests: u64,
    repeats: u64,
    source_bytes_repeated: u64,
    failed: u64,
    repeat_us: u64,
    decoded_repeat_bytes: u64,
    simulated_hit_bytes: [u64; 4],
}

#[derive(Default)]
struct History {
    last: HashMap<Key, u64>,
    position: u64,
    resets: u64,
    counts: [Counts; 2],
}

static HISTORY: LazyLock<Mutex<History>> = LazyLock::new(Default::default);

pub(super) struct Reading {
    start: Instant,
    mip: bool,
    size: u32,
    distance: Option<u64>,
}

impl History {
    fn ask(&mut self, key: Key, mip: bool) -> Reading {
        if self.last.len() >= LIMIT && !self.last.contains_key(&key) {
            self.last.clear();
            self.resets += 1;
        }
        let distance = self
            .last
            .insert(key, self.position)
            .map(|p| self.position.wrapping_sub(p));
        self.position = self.position.wrapping_add(u64::from(key.destination));
        let c = &mut self.counts[mip as usize];
        c.requests += 1;
        if distance.is_some() {
            c.repeats += 1;
            c.source_bytes_repeated += u64::from(key.source);
        }
        Reading {
            start: Instant::now(),
            mip,
            size: key.destination,
            distance,
        }
    }

    fn record(&mut self, r: Reading, served: Served) {
        let c = &mut self.counts[r.mip as usize];
        if matches!(served, Served::Failed) {
            c.failed += 1;
            return;
        }
        let Some(distance) = r.distance else { return };
        c.repeat_us += r.start.elapsed().as_micros() as u64;
        if matches!(served, Served::Decoded) {
            c.decoded_repeat_bytes += u64::from(r.size);
            for (bytes, mib) in c.simulated_hit_bytes.iter_mut().zip(KEEPS) {
                if distance <= mib << 20 {
                    *bytes += u64::from(r.size);
                }
            }
        }
    }
}

pub(super) fn begin(r: &QueuedRequest, mip: bool) -> Option<Reading> {
    let file = r.file_source()?;
    // SAFETY: QueuedRequest retains this file until the worker releases it after execution.
    let generation = unsafe { (*file).state.generation };
    let key = Key {
        generation,
        offset: r.offset,
        source: r.source_size,
        destination: r.destination_size,
        intermediate: r.intermediate_size,
        options: r.options & (ZLIB | BCPACK),
    };
    Some(
        HISTORY
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .ask(key, mip),
    )
}

pub(super) fn finish(reading: Option<Reading>, served: Served) {
    if let Some(r) = reading {
        HISTORY
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .record(r, served);
    }
}

pub(super) fn report() {
    let mut h = HISTORY.lock().unwrap_or_else(|e| e.into_inner());
    let [other, mip] = std::mem::take(&mut h.counts);
    let resets = std::mem::take(&mut h.resets);
    drop(h);
    tracing::info!(?mip, ?other, ?resets, keep_mib = ?KEEPS, "dstorage file rereads by destination, simulated byte distance");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tracks_mip_distance_without_counting_cached_reads_as_decodes() {
        let mut h = History::default();
        let key = Key {
            generation: 1,
            offset: 0,
            source: 64,
            destination: 128 << 20,
            intermediate: 0,
            options: ZLIB,
        };
        let first = h.ask(key, true);
        assert_eq!(first.distance, None);
        let other = h.ask(
            Key {
                generation: 2,
                ..key
            },
            false,
        );
        assert_eq!(other.distance, None);
        let r = h.ask(key, true);
        h.record(r, Served::Decoded);
        let r = h.ask(key, true);
        h.record(r, Served::Stored);
        assert_eq!(h.counts[1].repeats, 2);
        assert_eq!(
            h.counts[1].simulated_hit_bytes,
            [0, 128 << 20, 128 << 20, 128 << 20]
        );
    }
}
