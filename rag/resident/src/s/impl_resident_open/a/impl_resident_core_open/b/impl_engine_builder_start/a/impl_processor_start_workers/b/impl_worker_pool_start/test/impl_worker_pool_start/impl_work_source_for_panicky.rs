use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::panicky::Panicky;
use crate::a::step_worker::StepWorker;
use crate::b::work_source::WorkSource;
use std::sync::atomic::Ordering;
use crate::a::step_worker::StepWorker::Idle;
use std::sync::atomic::Ordering::SeqCst;

impl WorkSource for Panicky {
    fn run_once(&self, _worker: usize) -> StepWorker {
        if self.calls.fetch_add(1, SeqCst) == 0 {
            panic!("boom");
        }
        Idle
    }
}
