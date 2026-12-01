use crate::f::batch_executor::BatchExecutor;
use crate::h::fused_max_sim::FusedMaxSim;
use std::time::Duration;

impl<E: BatchExecutor> FusedMaxSim<E> {
    fn with_time_budget(mut self, time_budget: Duration) -> Self {
        self.time_budget = time_budget;
        self
    }
}
