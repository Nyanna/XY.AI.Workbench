use crate::i::processor::Processor;
use crate::g::task_planner::TaskPlanner;
use crate::d::worker_pool::WorkerPool;
use crate::a::lock::lock;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option::Some;

impl<D, T, E, O, V, R, OE, PL> Processor<D, T, E, O, V, R, OE, PL> {
    pub(crate) fn stop_workers(&self) {
        let pool = lock(&self.pool).take();
        if let Some(pool) = pool {
            pool.stop();
        }
    }
}
