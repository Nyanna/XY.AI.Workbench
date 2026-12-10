use crate::a::stage_worker::StageWorker;
use crate::a::worker_report::WorkerReport;
use crate::i::worker_loop::WorkerLoop;
use std::time::Instant;

impl WorkerLoop {
    fn step_for_test(&mut self, now: Instant) -> Option<(StageWorker, WorkerReport)> {
        let (progress, hints) = self.step_gpu(now);
        progress.or_else(|| self.step_general(now, &hints))
    }

    pub(crate) fn run_once(&mut self, now: Instant) -> Option<StageWorker> {
        self.step_for_test(now).map(|(stage, _)| stage)
    }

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
