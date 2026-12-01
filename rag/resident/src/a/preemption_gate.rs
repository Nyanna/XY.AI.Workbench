use std::default::Default;
use std::sync::atomic::AtomicUsize;

/// Shared state giving query tasks precedence over indexing chunks.
#[derive(Debug, Default)]
pub(crate) struct PreemptionGate {
    pub(crate) waiting_queries: AtomicUsize,
}
