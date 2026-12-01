use crate::b::load_meter::LoadMeter;
use crate::a::state_load::StateLoad;
use std::time::Duration;

impl LoadMeter {
    /// Records that `entries` were processed in `elapsed`.
    pub(crate) fn record(&self, entries: usize, elapsed: Duration) {
        if elapsed.is_zero() {
            return;
        }
        let sample = entries as f64 / elapsed.as_secs_f64();
        if !sample.is_finite() {
            return;
        }
        let mut state = self.lock();
        let next = if state.seeded {
            self.alpha * sample + (1.0 - self.alpha) * state.throughput
        } else {
            sample
        };
        if !next.is_finite() {
            return;
        }
        state.throughput = next.max(0.0);
        state.seeded = true;
    }
}
