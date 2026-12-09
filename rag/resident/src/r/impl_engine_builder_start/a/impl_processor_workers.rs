use crate::a::lock::lock;
use crate::a::notifier_worker::NotifierWorker;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::d::worker_pool::WorkerPool;
use crate::i::processor::Processor;
use crate::i::worker_loop::WorkerLoop;
use crate::j::engine_work::EngineWork;
use std::sync::{Arc, Mutex};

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

    pub(crate) fn stop_workers(&self) {
        let pool = lock(&self.pool).take();
        if let Some(pool) = pool {
            pool.stop();
        }
    }
}

#[cfg(test)]
#[path = "test/processor_workers.rs"]
mod tests;
