use std::sync::atomic::AtomicUsize;

/// Reports `true` from the given call on (1-based).
pub(crate) struct PendingFromCpu {
    pub(crate) calls: AtomicUsize,
    pub(crate) from: usize,
}
