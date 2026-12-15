use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_processor_start_workers::b::impl_worker_pool_start::impl_worker_pool_start::tests::counting_worker::CountingWorker;
use crate::a::step_worker::StepWorker;
use crate::b::work_source::WorkSource;
use crate::a::lock::lock;
use std::sync::atomic::Ordering;
use crate::a::step_worker::StepWorker::Idle;
use crate::a::step_worker::StepWorker::Worked;
use std::sync::atomic::Ordering::SeqCst;

impl WorkSource for CountingWorker {
    fn run_once(&self, worker: usize) -> StepWorker {
        self.calls.fetch_add(1, SeqCst);
        lock(&self.seen).insert(worker);
        let ok = self
            .budget
            .try_update(SeqCst, SeqCst, |b| b.checked_sub(1))
            .is_ok();
        if ok { Worked } else { Idle }
    }
}
