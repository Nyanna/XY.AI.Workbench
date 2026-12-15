use crate::d::worker_pool::WorkerPool;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl WorkerPool {
    pub(crate) fn worker_count(&self) -> usize {
        self.count.load(SeqCst)
    }
}
