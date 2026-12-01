#[cfg(test)]
use crate::r::impl_engine_builder_start::b::impl_worker_pool_start::impl_worker_pool_start::tests::panicky::Panicky;
use crate::a::step_worker::StepWorker;
use crate::b::work_source::WorkSource;
use std::sync::atomic::Ordering;

impl WorkSource for Panicky {
    fn run_once(&self, _worker: usize) -> StepWorker {
        if self.calls.fetch_add(1, Ordering::SeqCst) == 0 {
            panic!("boom");
        }
        StepWorker::Idle
    }
}
