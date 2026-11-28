//! Times for the serial translation baseline. All instants use the same clock.
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Default)]
pub(super) struct Times {
    pub closed: Option<Instant>,
    pub ended: Option<Instant>,
    pub busy: Duration,
    pub calls: u64,
    pub total_busy: Duration,
}

impl Times {
    pub fn chunk(&mut self, start: Instant, end: Instant, calls: u64, closed: bool) {
        self.calls += calls;
        self.total_busy += end - start;
        if let Some(close) = self.closed {
            self.busy += end.saturating_duration_since(start.max(close));
        }
        if closed {
            self.ended = Some(end);
        }
    }
    pub fn queued(self) -> Duration {
        self.ended
            .zip(self.closed)
            .map_or(Duration::ZERO, |(end, close)| {
                (end - close).saturating_sub(self.busy)
            })
    }
}

#[derive(Default)]
pub(super) struct Sample {
    pub tail: Duration,
    pub last: Times,
    pub biggest: bool,
}

pub(super) fn sample(submitted: Instant, lists: impl Iterator<Item = Times>) -> Option<Sample> {
    let mut largest = 0;
    let last = lists
        .inspect(|r| largest = largest.max(r.calls))
        .max_by_key(|r| r.ended)?;
    Some(Sample {
        tail: last.ended?.saturating_duration_since(submitted),
        last,
        biggest: last.calls == largest,
    })
}

pub(super) fn percentile(sorted: &[Duration], percent: usize) -> Duration {
    sorted
        .get((sorted.len() * percent).div_ceil(100).saturating_sub(1))
        .copied()
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn work_straddling_close_counts_only_its_overlap() {
        let t = Instant::now();
        let mut list = Times {
            closed: Some(t + ms(5)),
            ..Times::default()
        };
        list.chunk(t, t + ms(3), 40, false);
        list.chunk(t + ms(3), t + ms(8), 20, false);
        list.chunk(t + ms(12), t + ms(14), 5, true);
        assert_eq!((list.calls, list.busy, list.queued()), (65, ms(5), ms(4)));
    }

    #[test]
    fn tail_uses_the_last_to_finish_and_the_submission_owns_its_timestamp() {
        let t = Instant::now();
        let a = Times {
            calls: 15,
            ended: Some(t + ms(8)),
            ..Times::default()
        };
        let b = Times {
            calls: 80,
            ended: Some(t + ms(2)),
            ..Times::default()
        };
        let first = sample(t + ms(3), [a, b].into_iter()).unwrap();
        assert_eq!(
            (first.tail, first.last.calls, first.biggest),
            (ms(5), 15, false)
        );
        assert_eq!(sample(t + ms(9), [a].into_iter()).unwrap().tail, ms(0));
        assert!(sample(t, [].into_iter()).is_none());
    }

    #[test]
    fn tail_percentiles_use_nearest_rank() {
        let tails: Vec<_> = (1..=10).map(ms).collect();
        assert_eq!(percentile(&tails, 50), ms(5));
        assert_eq!(percentile(&tails, 90), ms(9));
        assert_eq!(percentile(&[], 90), ms(0));
    }
}
