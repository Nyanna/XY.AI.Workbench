use crate::a::resource_kind::ResourceKind;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use std::option::Option;
use std::time::Instant;

impl WorkerLoop {
    pub(crate) fn step_for_test(&mut self, now: Instant) -> Option<(StageWorker, WorkerReport)> {
        let (progress, hints) = self.step_gpu(now);
        progress.or_else(|| self.step_general(now, &hints))
    }
}
