use crate::a::notifier_worker::NotifierWorker;
use crate::c::shared_worker::SharedWorker;
use crate::d::worker_pool::WorkerPool;
use std::clone::Clone;

impl WorkerPool {
    pub(crate) fn notifier(&self) -> NotifierWorker {
        self.shared.notifier.clone()
    }
}
