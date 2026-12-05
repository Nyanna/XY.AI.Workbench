use std::sync::atomic::AtomicUsize;

/// Counts one worker as active while it is alive.
pub(crate) struct ActiveWorker<'a> {
    pub(crate) count: &'a AtomicUsize,
}
