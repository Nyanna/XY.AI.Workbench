use std::marker::Send;
use std::marker::Sync;

/// Monotonic, non-decreasing time source in nanoseconds.
pub(crate) trait Clock: Send + Sync {
    fn now_ns(&self) -> u64;
}
