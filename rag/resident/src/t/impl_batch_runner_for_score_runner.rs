use crate::a::launch::Launch;
use crate::a::operation_kind::OperationKind;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::f::batch_runner::BatchRunner;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::score_runner::ScoreRunner;
use crate::t::similarity_step::similarity_step;
use crate::t::top_k_step::top_k_step;
use std::result::Result;

impl BatchRunner<ResidentStep> for ScoreRunner {
    fn run(&self, _lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let steps = std::mem::take(&mut batch.tasks);
        self.closer.run_each(steps, |step| match step.step.node.operation.kind() {
            OperationKind::TopK => top_k_step(step),
            _ => similarity_step(&self.store, step),
        });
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
#[path = "test/impl_batch_runner_for_score_runner.rs"]
mod tests;
