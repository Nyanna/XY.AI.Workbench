use crate::a::monotonic_clock::MonotonicClock;
use std::time::Instant;

impl MonotonicClock {
    pub(crate) fn new() -> Self {
        MonotonicClock { epoch: Instant::now() }
    }
}

#[cfg(test)]
#[path = "test/impl_monotonic_clock_new.rs"]
mod tests;
