use crate::a::stage_worker::StageWorker;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use std::default::Default;
use std::option::Option::Some;
use std::time::Instant;

impl WorkerLoop {
    /// Repeats `run_once` until it returns `None`.
    pub(crate) fn run_until_idle(&mut self) -> WorkerReport {
        let mut total = WorkerReport::default();
        while let Some((_, delta)) = self.step(Instant::now()) {
            total.absorb(&delta);
        }
        total
    }
}
