use parking_lot::Mutex;
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

pub(crate) struct TestHandle {
    pub(crate) remaining: AtomicUsize,
    pub(crate) log: Arc<Mutex<Vec<u32>>>,
}
