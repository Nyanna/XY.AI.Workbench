use crate::j::engine_work::EngineWork;
use crate::a::notifier_worker::NotifierWorker;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::i::processor::Processor;
use crate::g::task_planner::TaskPlanner;
use crate::i::worker_loop::WorkerLoop;
use crate::d::worker_pool::WorkerPool;
use crate::a::lock::lock;
use std::clone::Clone;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::ops::DerefMut;
use std::ops::FnMut;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::Mutex;

impl<D, T, E, O, V, R, OE, PL> Processor<D, T, E, O, V, R, OE, PL> {
    pub(crate) fn start_workers(
        &self,
        cfg: PoolConfig,
        mut make_loop: impl FnMut() -> WorkerLoop,
    ) -> Result<NotifierWorker, PoolError> {
        let mut owner = lock(&self.pool);
        assert!(owner.is_none());
        let gpu_turn = Arc::new(Mutex::new(()));
        let loops = (0..cfg.effective_workers())
            .map(|_| {
                let mut worker = make_loop();
                worker.gpu_turn = Arc::clone(&gpu_turn);
                Mutex::new(worker)
            })
            .collect();
        let pool = WorkerPool::start(cfg, Arc::new(EngineWork { loops }))?;
        let notifier = pool.notifier();
        *owner = Some(pool);
        Ok(notifier)
    }
}

#[cfg(test)]
#[path = "test/impl_processor_start_workers.rs"]
mod tests;
