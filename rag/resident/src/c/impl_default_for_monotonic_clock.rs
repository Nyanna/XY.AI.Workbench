use crate::a::monotonic_clock::MonotonicClock;
use std::default::Default;

impl Default for MonotonicClock {
    fn default() -> Self {
        MonotonicClock::new()
    }
}
