use crate::c::shared_worker::SharedWorker;
use crate::d::worker_pool::WorkerPool;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl WorkerPool {
    pub(crate) fn is_running(&self) -> bool {
        !self.shared.stop.load(SeqCst)
    }
}
