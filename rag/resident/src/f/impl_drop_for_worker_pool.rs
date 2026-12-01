use crate::d::worker_pool::WorkerPool;
use std::ops::Drop;

impl Drop for WorkerPool {
    fn drop(&mut self) {
        self.stop();
    }
}
