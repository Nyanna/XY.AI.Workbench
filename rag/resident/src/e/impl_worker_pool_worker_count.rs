use std::sync::atomic::Ordering::SeqCst;
use crate::d::worker_pool::WorkerPool;

impl WorkerPool {
    pub(crate) fn worker_count(&self) -> usize {
        self.count.load(SeqCst)
    }
}
