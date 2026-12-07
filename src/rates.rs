use std::collections::BTreeMap;
use std::time::{Duration, Instant};

pub type Counters = BTreeMap<u64, (u64, u64)>;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rates {
    pub download: f64,
    pub upload: f64,
}

#[derive(Default)]
pub struct Sampler {
    previous: Option<(Instant, Counters)>,
}

impl Sampler {
    pub fn clear(&mut self) {
        self.previous = None;
    }

    pub fn update(&mut self, now: Instant, counters: Counters) -> Option<Rates> {
        let (before, previous) = self.previous.replace((now, counters))?;
        let (_, current) = self.previous.as_ref()?;
        let elapsed = now.checked_duration_since(before)?;
        // A long sampling gap, such as after sleep, needs a fresh baseline.
        if elapsed.is_zero() || elapsed > Duration::from_secs(3) {
            return None;
        }

        let mut bytes = None;
        for (id, &(rx, tx)) in current {
            let Some(&(before_rx, before_tx)) = previous.get(id) else {
                continue;
            };
            if let (Some(rx), Some(tx)) = (rx.checked_sub(before_rx), tx.checked_sub(before_tx)) {
                let (total_rx, total_tx) = bytes.get_or_insert((0_f64, 0_f64));
                *total_rx += rx as f64;
                *total_tx += tx as f64;
            }
        }

        let (rx, tx) = bytes?;
        Some(Rates {
            download: rx / elapsed.as_secs_f64(),
            upload: tx / elapsed.as_secs_f64(),
        })
    }
}

pub fn format_rate(bytes_per_second: f64) -> (String, &'static str) {
    for (scale, unit) in [(1e9, "GB/s"), (1e6, "MB/s"), (1e3, "KB/s")] {
        if bytes_per_second >= scale {
            return (format!("{:.2}", bytes_per_second / scale), unit);
        }
    }
    (format!("{bytes_per_second:.0}"), "B/s")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_rates_over_elapsed_time_and_keeps_idle_zero() {
        let t = Instant::now();
        let mut sampler = Sampler::default();
        let counters = [(1, (1000, 100)), (2, (0, 200))].into();
        assert_eq!(sampler.update(t, counters), None);
        let counters: Counters = [(1, (3000, 200)), (2, (1000, 300))].into();
        assert_eq!(
            sampler.update(t + Duration::from_secs(2), counters.clone()),
            Some(Rates {
                download: 1500.0,
                upload: 100.0
            })
        );
        assert_eq!(
            sampler.update(t + Duration::from_secs(3), counters),
            Some(Rates {
                download: 0.0,
                upload: 0.0
            })
        );
    }

    #[test]
    fn new_interfaces_resets_and_long_gaps_never_create_spikes() {
        let t = Instant::now();
        let mut sampler = Sampler::default();
        sampler.update(t, [(1, (8000, 8000))].into());
        assert_eq!(
            sampler.update(
                t + Duration::from_secs(1),
                [(1, (1, 2)), (2, (80000, 20000))].into()
            ),
            None
        );
        assert_eq!(
            sampler.update(t + Duration::from_secs(10), [(1, (100000, 200000))].into()),
            None
        );
        sampler.clear();
        assert_eq!(
            sampler.update(t + Duration::from_secs(11), [(1, (200000, 300000))].into()),
            None
        );
    }
}
