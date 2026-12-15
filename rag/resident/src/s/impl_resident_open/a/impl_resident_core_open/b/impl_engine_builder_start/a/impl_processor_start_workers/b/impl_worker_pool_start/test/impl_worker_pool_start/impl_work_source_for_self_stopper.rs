use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::self_stopper::SelfStopper;
use crate::a::step_worker::StepWorker;
use crate::b::work_source::WorkSource;
use crate::d::worker_pool::WorkerPool;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option::Some;
use std::sync::atomic::Ordering;
use crate::a::step_worker::StepWorker::Idle;
use std::sync::atomic::Ordering::SeqCst;

impl WorkSource for SelfStopper {
    fn run_once(&self, _worker: usize) -> StepWorker {
        let pool = lock(&self.pool).clone();
        if let Some(p) = pool {
            p.stop();
            self.done.store(true, SeqCst);
        }
        Idle
    }
}
