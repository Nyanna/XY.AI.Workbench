use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

pub(crate) struct CountingFeed {
    pub(crate) pulls: Arc<AtomicUsize>,
}
