use crate::b::hooks::Hooks;
use crate::a::monotonic_clock::MonotonicClock;
use crate::a::never_pending::NeverPending;
use std::default::Default;
use std::sync::Arc;

impl Default for Hooks {
    fn default() -> Self {
        Hooks {
            clock: Arc::new(MonotonicClock::new()),
            pending: Arc::new(NeverPending),
        }
    }
}
