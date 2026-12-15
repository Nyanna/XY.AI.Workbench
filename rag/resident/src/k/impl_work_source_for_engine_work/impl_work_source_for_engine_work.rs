use crate::j::engine_work::EngineWork;
use crate::a::resource_kind::ResourceKind;
use crate::k::impl_work_source_for_engine_work::a::stage_worker::StageWorker;
use crate::a::step_worker::StepWorker;
use crate::b::work_source::WorkSource;
use crate::i::worker_loop::WorkerLoop;
use crate::a::worker_report::WorkerReport;
use crate::a::lock::lock;
use std::clone::Clone;
use std::ops::DerefMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::time::Instant;
use crate::a::step_worker::StepWorker::Idle;
use crate::a::step_worker::StepWorker::Worked;

impl WorkSource for EngineWork {
    fn run_once(&self, worker: usize) -> StepWorker {
        let Some(slot) = self.loops.get(worker) else {
            return Idle;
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
        if progress.is_some() { Worked } else { Idle }
    }
}
