use crate::a::lock::lock;
use crate::a::notifier_worker::NotifierWorker;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::d::worker_pool::WorkerPool;
use crate::i::processor::Processor;
use crate::i::worker_loop::WorkerLoop;
use crate::j::engine_work::EngineWork;
use std::sync::Arc;
use std::sync::Mutex;
impl<D, T, E, O, V, R, OE, PL> Processor<D, T, E, O, V, R, OE, PL> {
    pub(crate) fn start_workers(
        &self,
        cfg: PoolConfig,
        has_gpu: bool,
        mut make_loop: impl FnMut(bool) -> WorkerLoop,
    ) -> Result<NotifierWorker, PoolError> {
        let mut owner = lock(&self.pool);
        assert!(owner.is_none());
        let cfg = if has_gpu && cfg.effective_workers() < 2 {
            PoolConfig {
                min_workers: 2,
                max_workers: Some(2),
            }
        } else {
            cfg
        };
        let loops = (0..cfg.effective_workers())
            .map(|index| Mutex::new(make_loop(has_gpu && index == 0)))
            .collect();
        let gpu_idle = has_gpu.then(|| Mutex::new(Vec::new()));
        let pool = WorkerPool::start(cfg, Arc::new(EngineWork { loops, gpu_idle }))?;
        let notifier = pool.notifier();
        *owner = Some(pool);
        Ok(notifier)
    }
}
#[cfg(test)]
#[path = "test/impl_processor_start_workers.rs"]
mod tests;
