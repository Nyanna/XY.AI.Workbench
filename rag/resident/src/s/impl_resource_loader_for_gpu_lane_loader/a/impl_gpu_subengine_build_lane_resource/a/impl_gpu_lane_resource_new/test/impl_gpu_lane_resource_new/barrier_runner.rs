use std::sync::Arc;
use std::sync::Condvar;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

/// Runner whose runs wait until `parties` runs are inside at once, at most `timeout`.
pub(crate) struct BarrierRunner {
    pub(crate) parties: usize,
    pub(crate) timeout: Duration,
    pub(crate) inside: Mutex<usize>,
    pub(crate) all_inside: Condvar,
    /// Runs that saw all parties inside.
    pub(crate) met: AtomicUsize,
    /// Active workers of the sub-engine.
    pub(crate) active: Arc<AtomicUsize>,
    pub(crate) peak_active: AtomicUsize,
}
