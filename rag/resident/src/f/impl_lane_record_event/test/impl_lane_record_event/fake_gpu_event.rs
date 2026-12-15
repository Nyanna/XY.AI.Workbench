use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::sync::atomic::AtomicUsize;

#[derive(Debug)]
pub(crate) struct FakeGpuEvent {
    pub(crate) ready: AtomicBool,
    pub(crate) fail: AtomicBool,
    pub(crate) queries: Arc<AtomicUsize>,
}
