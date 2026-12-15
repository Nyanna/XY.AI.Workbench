use std::sync::Arc;
use std::sync::atomic::AtomicBool;

#[derive(Debug)]
pub(crate) struct MockEventLane {
    pub(crate) done: Arc<AtomicBool>,
    pub(crate) fail: Arc<AtomicBool>,
}
