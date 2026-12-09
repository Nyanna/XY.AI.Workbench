use crate::a::pool_config::PoolConfig;
use crate::r::impl_engine_builder_start::a::impl_pool_config_effective_workers::a::default_max_workers::default_max_workers;
use std::cmp::Ord;

impl PoolConfig {
    pub(crate) fn for_model_overlap(model_threads: usize) -> Self {
        let budget = default_max_workers();
        let workers = (budget / model_threads.max(1)).saturating_add(1).clamp(2, budget.max(2));
        Self {
            min_workers: workers,
            max_workers: Some(workers),
        }
    }

    /// Number of worker threads `WorkerPool::start` spawns for this configuration.
    pub(crate) fn effective_workers(&self) -> usize {
        let limit = self.max_workers.unwrap_or_else(default_max_workers).max(1);
        self.min_workers.clamp(1, limit)
    }
}
