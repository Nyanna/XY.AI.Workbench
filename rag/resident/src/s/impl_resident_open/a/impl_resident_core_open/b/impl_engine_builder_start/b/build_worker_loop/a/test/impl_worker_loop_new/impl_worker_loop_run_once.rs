use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use std::option::Option;
use std::time::Instant;

impl WorkerLoop {
    pub(crate) fn run_once(&mut self, now: Instant) -> Option<StageWorker> {
        self.step_for_test(now).map(|(stage, _)| stage)
    }
}
