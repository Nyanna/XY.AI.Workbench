use crate::d::worker_pool::WorkerPool;
use std::sync::atomic::Ordering;

impl WorkerPool {
    pub(crate) fn worker_count(&self) -> usize {
        self.count.load(Ordering::SeqCst)
    }
}
