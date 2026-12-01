use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[derive(Debug)]
pub(crate) struct MockStreamLane {
    pub(crate) done: Arc<AtomicBool>,
    pub(crate) fail: Arc<AtomicBool>,
}
