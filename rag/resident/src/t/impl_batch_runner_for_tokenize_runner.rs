use crate::a::launch::Launch;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::f::batch_runner::BatchRunner;
use crate::k::cpu_context::CpuContext;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::tokenize_runner::TokenizeRunner;
use crate::t::tokenize_step::tokenize_step;
use std::result::Result;

impl BatchRunner<ResidentStep> for TokenizeRunner {
    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let steps = std::mem::take(&mut batch.tasks);
        let ctx = CpuContext::new(&self.sub, lane);
        self.closer.run_each(steps, |step| tokenize_step(&ctx, step));
        Launch::Finished
    }

    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {
    }
}

#[cfg(test)]
#[path = "test/impl_batch_runner_for_tokenize_runner.rs"]
mod tests;
