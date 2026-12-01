use crate::a::step_worker::StepWorker;
use std::marker::Send;
use std::marker::Sync;

/// Implemented by the Processor. Called concurrently from all workers.
pub(crate) trait WorkSource: Send + Sync + 'static {
    fn run_once(&self, worker: usize) -> StepWorker;
}
