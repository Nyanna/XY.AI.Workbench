use std::sync::atomic::Ordering::SeqCst;
use crate::c::shared_worker::SharedWorker;
use crate::d::worker_pool::WorkerPool;

impl WorkerPool {
    pub(crate) fn is_running(&self) -> bool {
        !self.shared.stop.load(SeqCst)
    }
}
