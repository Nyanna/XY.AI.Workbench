use crate::j::engine_work::EngineWork;
use crate::a::stage_worker::StageWorker;
use crate::a::step_worker::StepWorker;
use crate::b::work_source::WorkSource;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use crate::a::lock::lock;
use std::option::Option::Some;
use std::time::Instant;

impl WorkSource for EngineWork {
    fn run_once(&self, worker: usize) -> StepWorker {
        let Some(slot) = self.loops.get(worker) else {
            return StepWorker::Idle;
        };
        if lock(slot).step(Instant::now()).is_some() {
            StepWorker::Worked
        } else {
            StepWorker::Idle
        }
    }
}
