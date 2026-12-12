use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use std::default::Default;
use std::option::Option::Some;
use std::time::Instant;

impl WorkerLoop {
    pub(crate) fn run_until_idle(&mut self) -> WorkerReport {
        let mut total = WorkerReport::default();
        while let Some((_, delta)) = self.step_for_test(Instant::now()) {
            total.operations += delta.operations;
            total.gpu_results += delta.gpu_results;
            total.claimed += delta.claimed;
            total.expanded += delta.expanded;
        }
        total
    }
}
