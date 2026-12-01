use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::vec::Vec;

pub(crate) struct SharedMemorySink {
        pub(crate) words: Arc<Vec<AtomicU64>>,
    }
