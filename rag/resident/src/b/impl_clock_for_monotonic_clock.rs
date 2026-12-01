use crate::a::clock::Clock;
use crate::a::monotonic_clock::MonotonicClock;
use std::convert::TryFrom;

impl Clock for MonotonicClock {
    fn now_ns(&self) -> u64 {
        u64::try_from(self.epoch.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}
