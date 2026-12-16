use std::sync::atomic::AtomicU64;

/// Advances by a fixed step on every call.
pub(crate) struct StepClockGpu {
    pub(crate) now: AtomicU64,
    pub(crate) step: u64,
}
