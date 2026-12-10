use crate::a::lock::lock;
use crate::a::step_worker::StepWorker;
use crate::b::work_source::WorkSource;
use crate::j::engine_work::EngineWork;
use std::time::Instant;
impl WorkSource for EngineWork {
    fn run_once(&self, worker: usize) -> StepWorker {
        let Some(slot) = self.loops.get(worker) else {
            return StepWorker::Idle;
        };
        let mut worker_loop = lock(slot);
        let now = Instant::now();
        let progress = match &self.gpu_idle {
            Some(gpu_idle) if worker == 0 => {
                let (progress, hints) = worker_loop.step_gpu(now);
                *lock(gpu_idle) = hints;
                progress
            }
            Some(gpu_idle) => {
                let hints = lock(gpu_idle).clone();
                worker_loop.step_general(now, &hints)
            }
            None => worker_loop.step_general(now, &[]),
        };
        if progress.is_some() { StepWorker::Worked } else { StepWorker::Idle }
    }
}
