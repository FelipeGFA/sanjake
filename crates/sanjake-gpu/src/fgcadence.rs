//! The title's present cadence as frame generation paces to it: a step of
//! more than 250 ms (a stall, a load) starts it again, and a hitch (a step
//! over twice the last and 40 ms more) is not generated to.
//! Adapted from sanjake-nomesh-patch (crates/sanjake-gpu/src/fgcadence.rs), GPL-3.0.

use std::time::Duration;

// PengVIn framegen::BaseRate. Count title frames only, including while interpolation is paused.
#[derive(Default)]
pub(crate) struct BaseRate {
    last: Option<std::time::Instant>,
    elapsed: Duration,
    frames: u32,
    streak: u8,
    paused: bool,
}

impl BaseRate {
    pub(crate) fn paused(&mut self, now: std::time::Instant) -> bool {
        static ENABLED: std::sync::LazyLock<bool> =
            std::sync::LazyLock::new(|| sanjake_core::switch::on("SANJAKE_FG_RATE_GUARD"));
        if !*ENABLED {
            return false;
        }
        if let Some(last) = self.last.replace(now) {
            self.observe(now.saturating_duration_since(last));
        }
        self.paused
    }

    fn observe(&mut self, step: Duration) {
        if step >= MAX_INTERVAL {
            self.elapsed = Duration::ZERO;
            self.frames = 0;
            self.streak = 0;
            return;
        }
        self.elapsed += step;
        self.frames += 1;
        if self.elapsed < Duration::from_secs(1) {
            return;
        }
        let fps = f64::from(self.frames) / self.elapsed.as_secs_f64();
        self.elapsed = Duration::ZERO;
        self.frames = 0;
        let crossing = if self.paused { fps > 40.0 } else { fps < 30.0 };
        self.streak = if crossing { self.streak + 1 } else { 0 };
        if self.streak >= if self.paused { 2 } else { 3 } {
            self.streak = 0;
            self.paused = !self.paused;
            tracing::info!(fps, paused = self.paused, "frame generation: base rate changed");
        }
    }
}

const MAX_INTERVAL: Duration = Duration::from_millis(250);
const MIN_INTERVAL: Duration = Duration::from_millis(4);

#[derive(Default)]
pub(crate) struct Cadence {
    previous: Option<Duration>,
    interval: Option<Duration>,
}

impl Cadence {
    pub(crate) fn observe(&mut self, step: Duration) -> Option<Duration> {
        if step.is_zero() || step > MAX_INTERVAL {
            *self = Self::default();
            return None;
        }
        let previous = self.previous.replace(step);
        if previous.is_some_and(|last| step > (last * 2).max(last + Duration::from_millis(40))) {
            self.interval = None;
            return None;
        }
        let step = clamp_step(step);
        let interval = self.interval.map_or(step, |last| ((last + step) / 2).min(step));
        self.interval = Some(interval);
        Some(interval)
    }
}

pub(crate) fn clamp_step(step: Duration) -> Duration {
    step.clamp(MIN_INTERVAL, MAX_INTERVAL)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration { Duration::from_millis(n) }

    #[test]
    fn base_rate_requires_consecutive_slow_or_fast_seconds() {
        let mut rate = BaseRate::default();
        let run = |rate: &mut BaseRate, count, step| {
            for _ in 0..count {
                rate.observe(ms(step));
            }
        };
        run(&mut rate, 50, 40);
        rate.observe(ms(250));
        run(&mut rate, 50, 40);
        assert!(!rate.paused);
        run(&mut rate, 25, 40);
        assert!(rate.paused);
        run(&mut rate, 50, 20);
        run(&mut rate, 40, 25);
        run(&mut rate, 50, 20);
        assert!(rate.paused);
        run(&mut rate, 50, 20);
        assert!(!rate.paused);
    }

    #[test]
    fn stable_low_fps_remains_eligible() {
        for n in [67, 83, 100, 125, 167, 200, 250] {
            let mut c = Cadence::default();
            assert_eq!(c.observe(ms(33)), Some(ms(33)));
            if n > 73 {
                assert_eq!(c.observe(ms(n)), None);
            } else {
                assert!(c.observe(ms(n)).is_some());
            }
            for _ in 0..20 {
                assert!(c.observe(ms(n)).is_some());
            }
            let pace = c.observe(ms(n)).unwrap();
            assert!(pace <= ms(n) && pace >= ms(n-1));
        }
    }

    #[test]
    fn low_fps_jitter_and_pacing() {
        let mut c = Cadence::default();
        for n in [100, 130, 85, 140, 100, 170, 90, 100] {
            let pace = c.observe(ms(n)).unwrap();
            assert!(pace <= ms(n));
            assert!(pace >= ms(85));
        }
    }

    #[test]
    fn stalls_reset_but_recover_on_real_frames() {
        let mut c = Cadence::default();
        assert_eq!(c.observe(ms(33)), Some(ms(33)));
        assert_eq!(c.observe(ms(200)), None);
        assert_eq!(c.observe(ms(33)), Some(ms(33)));
        assert_eq!(c.observe(ms(500)), None);
        assert_eq!(c.observe(ms(100)), Some(ms(100)));
        assert_eq!(c.observe(ms(1000)), None);
        assert_eq!(c.observe(ms(200)), Some(ms(200)));
        assert_eq!(c.observe(ms(251)), None);
        assert_eq!(c.observe(Duration::ZERO), None);
        assert_eq!(c.observe(ms(125)), Some(ms(125)));
    }

    #[test]
    fn timing_bounds_match_low_fps() {
        assert_eq!(clamp_step(ms(1)), ms(4));
        assert_eq!(clamp_step(ms(100)), ms(100));
        assert_eq!(clamp_step(ms(200)), ms(200));
        assert_eq!(clamp_step(ms(500)), ms(250));
    }
}
