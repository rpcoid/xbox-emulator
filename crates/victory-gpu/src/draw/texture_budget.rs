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

#[cfg(test)]
mod tests {
    use super::*;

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
