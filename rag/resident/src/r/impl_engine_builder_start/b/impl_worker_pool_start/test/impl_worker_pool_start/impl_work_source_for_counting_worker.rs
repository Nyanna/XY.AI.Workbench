#[cfg(test)]
use crate::r::impl_engine_builder_start::b::impl_worker_pool_start::impl_worker_pool_start::tests::counting_worker::CountingWorker;
use crate::a::step_worker::StepWorker;
use crate::b::work_source::WorkSource;
use crate::a::lock::lock;
use std::sync::atomic::Ordering;

impl WorkSource for CountingWorker {
    fn run_once(&self, worker: usize) -> StepWorker {
        self.calls.fetch_add(1, Ordering::SeqCst);
        lock(&self.seen).insert(worker);
        let ok = self
            .budget
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |b| b.checked_sub(1))
            .is_ok();
        if ok { StepWorker::Worked } else { StepWorker::Idle }
    }
}
