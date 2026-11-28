use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// CPU time shared by the ordinary texture passes of one title frame.
/// A second recording thread can continue its draw while a pass is active.
#[derive(Default)]
pub(super) struct FrameBudget {
    frame: u64,
    spent: Duration,
}

pub(super) struct Pass<'a> {
    budget: MutexGuard<'a, FrameBudget>,
    started: Instant,
    left: Duration,
}

impl<'a> Pass<'a> {
    pub(super) fn try_begin(
        budget: &'a Mutex<FrameBudget>,
        frame: u64,
        limit: Duration,
    ) -> Option<Self> {
        let mut budget = budget.try_lock().ok()?;
        if frame < budget.frame {
            return None;
        }
        if frame > budget.frame {
            *budget = FrameBudget {
                frame,
                spent: Duration::ZERO,
            };
        }
        let left = limit.saturating_sub(budget.spent);
        (!left.is_zero()).then(|| Self {
            budget,
            started: Instant::now(),
            left,
        })
    }

    pub(super) fn left(&self) -> Duration {
        self.left.saturating_sub(self.started.elapsed())
    }
}

impl Drop for Pass<'_> {
    fn drop(&mut self) {
        self.budget.spent += self.started.elapsed();
    }
}

/// Default to faster checks for streamed-in memory while keeping the old
/// hold interval for a card with no room. An explicit setting still controls
/// both intervals; zero keeps the legacy pass-based estimate.
pub(super) fn retry_intervals(value: Option<&str>) -> (Option<u64>, Option<u64>) {
    match value.and_then(|v| v.trim().parse::<u64>().ok()) {
        Some(0) => (None, None),
        Some(ms) => (Some(ms), Some(ms)),
        None => (Some(1000), Some(4000)),
    }
}

/// Express a retry deadline in title frames, using the measured frame period.
pub(super) fn retry_frames(ms: u64, frame_ms: u64) -> u64 {
    (ms / frame_ms.max(1)).clamp(1, 256)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_defaults_and_overrides_preserve_full_card_backoff() {
        assert_eq!(retry_intervals(None), (Some(1000), Some(4000)));
        assert_eq!(retry_intervals(Some("bad")), (Some(1000), Some(4000)));
        assert_eq!(retry_intervals(Some(" 350 ")), (Some(350), Some(350)));
        assert_eq!(retry_intervals(Some("0")), (None, None));
        assert_eq!(retry_frames(1000, 100), 10);
        assert_eq!(retry_frames(4000, 100), 40);
        assert_eq!(retry_frames(1000, 300), 3);
    }

    #[test]
    fn streaming_retry_backoff_tracks_slow_title_frames() {
        assert_eq!(retry_frames(4000, 100), 40);
        assert_eq!(retry_frames(4000, 300), 13);
        assert_eq!(retry_frames(4000, 1), 256);
        assert_eq!(retry_frames(100, 300), 1);
    }

    #[test]
    fn ordinary_passes_share_time_and_do_not_wait_on_each_other() {
        let limit = Duration::from_secs(10);
        let total = Mutex::new(FrameBudget::default());
        let mut pass = Pass::try_begin(&total, 7, limit).unwrap();
        assert!(Pass::try_begin(&total, 7, limit).is_none());
        pass.started -= limit / 2;
        drop(pass);
        let mut next = Pass::try_begin(&total, 7, limit).unwrap();
        assert!(next.left() <= limit / 2);
        next.started -= limit;
        assert!(next.left().is_zero());
        drop(next);
        assert!(Pass::try_begin(&total, 7, limit).is_none());
        drop(Pass::try_begin(&total, 8, limit).unwrap());
        assert!(Pass::try_begin(&total, 7, limit).is_none());
    }
}
