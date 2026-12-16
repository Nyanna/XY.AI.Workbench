use std::thread::current as thread_current;
use crate::d::background_pool::BackgroundPool;
use crate::c::pool_shared::PoolShared;
use crate::b::queue_state::QueueState;
use crate::a::lock::lock;
use std::cmp::PartialEq;
use std::thread;

impl BackgroundPool {
    pub(crate) fn shutdown(&self) {
        lock(&self.shared.state).closed = true;
        self.shared.cv.notify_all();
        let mut workers = lock(&self.workers);
        let current = thread_current().id();
        for h in workers.drain(..) {
            if h.thread().id() == current {
                continue;
            }
            let _ = h.join();
        }
    }
}
