use crate::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use std::option::Option;
use std::time::Instant;

impl WorkerLoop {
    /// Executes exactly one operation: the first stage in priority order that makes progress.
    /// `None`: no stage made progress.
    pub(crate) fn run_once(&mut self, now: Instant) -> Option<StageWorker> {
        self.step(now).map(|(stage, _)| stage)
    }
}
