use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

#[derive(Debug)]
pub(crate) struct MockStreamSubengine {
    pub(crate) live: Arc<AtomicUsize>,
}
