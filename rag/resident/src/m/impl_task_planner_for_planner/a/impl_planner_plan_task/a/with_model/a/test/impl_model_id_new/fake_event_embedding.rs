use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

#[derive(Debug)]
pub(crate) struct FakeEventEmbedding {
    pub(crate) ready: Arc<AtomicBool>,
    pub(crate) syncs: Arc<AtomicUsize>,
}
