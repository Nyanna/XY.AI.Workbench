use std::sync::Arc;
use std::sync::atomic::AtomicU64;

pub(crate) struct MockQuery {
    pub(crate) free: Arc<AtomicU64>,
    pub(crate) total: u64,
}
