use std::collections::HashSet;
use std::sync::Mutex;
use std::sync::atomic::AtomicU64;

pub(crate) struct CountingWorker {
    pub(crate) calls: AtomicU64,
    pub(crate) budget: AtomicU64,
    pub(crate) seen: Mutex<HashSet<usize>>,
}
