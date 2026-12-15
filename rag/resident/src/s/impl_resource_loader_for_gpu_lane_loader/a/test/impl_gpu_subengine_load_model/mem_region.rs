use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use std::vec::Vec;

#[derive(Debug)]
pub(crate) struct MemRegion {
    pub(crate) bytes: Mutex<Vec<u8>>,
    pub(crate) live: Arc<AtomicUsize>,
}
