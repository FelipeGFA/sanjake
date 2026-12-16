/// Protected by LOOK. A refresh can race resource creation outside the lock.
#[derive(Default)]
pub(super) struct Placement {
    pub(super) bytes: u64,
    pending: u64,
}

impl Placement {
    pub(super) const fn new() -> Self {
        Self { bytes: 0, pending: 0 }
    }

    pub(super) fn refresh(&mut self) {
        self.bytes = self.pending;
    }

    pub(super) fn reserve(&mut self, size: u64, room: u64) -> bool {
        if size > room {
            return false;
        }
        self.bytes += size;
        self.pending += size;
        true
    }

    pub(super) fn finish(&mut self, size: u64, created: bool) {
        self.pending -= size;
        if !created {
            self.bytes -= size;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_racing_request_can_take_the_last_bytes() {
        let placed = std::sync::Mutex::new(Placement::new());
        let barrier = std::sync::Barrier::new(8);
        std::thread::scope(|s| {
            let workers: Vec<_> = (0..8).map(|_| s.spawn(|| {
                barrier.wait();
                let mut p = placed.lock().unwrap();
                let room = 24 - 16 - p.bytes;
                p.reserve(8, room)
            })).collect();
            assert_eq!(workers.into_iter().map(|w| usize::from(w.join().unwrap())).sum::<usize>(), 1);
        });
        let mut p = placed.into_inner().unwrap();
        assert_eq!(p.bytes, 8);
        assert!(!p.reserve(u64::MAX, 0));
        p.finish(8, true);
        p.refresh();
        assert_eq!(p.bytes, 0);
    }

    #[test]
    fn late_failure_returns_only_its_own_reservation() {
        let mut p = Placement::new();
        assert!(p.reserve(16, 16));
        p.refresh();
        assert!(p.reserve(4, 4));
        p.finish(4, true);
        p.finish(16, false);
        assert_eq!(p.bytes, 4);
        p.refresh();
        assert_eq!(p.bytes, 0);
    }
}
