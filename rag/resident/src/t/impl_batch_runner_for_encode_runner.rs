use crate::a::launch::Launch;
use crate::a::operation_kind::OperationKind;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::f::batch_runner::BatchRunner;
use crate::k::cpu_context::CpuContext;
use crate::t::cpu_op_error::cpu_op_error;
use crate::t::embed_batch::embed_batch;
use crate::t::encode_runner::EncodeRunner;
use crate::t::panic_reason::panic_reason;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::rows_step::rows_step;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result;

impl BatchRunner<ResidentStep> for EncodeRunner {
    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let ctx = CpuContext::new(&self.sub, lane);
        let embedding = batch
            .tasks
            .first()
            .is_some_and(|step| step.step.node.operation.kind() == OperationKind::Embedding);
        if !embedding {
            let steps = std::mem::take(&mut batch.tasks);
            self.closer.run_each(steps, |step| rows_step(step, self.dimension));
            return Launch::Finished;
        }
        let view: &ExecBatch<ResidentStep> = batch;
        let outcomes = catch_unwind(AssertUnwindSafe(|| embed_batch(&ctx, view)))
            .unwrap_or_else(|payload| {
                let reason = panic_reason(payload.as_ref());
                view.tasks
                    .iter()
                    .map(|_| Err(cpu_op_error(OperationKind::Embedding, reason.clone())))
                    .collect()
            });
        let mut outcomes = outcomes.into_iter();
        for mut step in std::mem::take(&mut batch.tasks) {
            let outcome = outcomes.next().unwrap_or_else(|| {
                Err(cpu_op_error(OperationKind::Embedding, "no result for the task"))
            });
            self.closer.close(&mut step, outcome);
        }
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
#[path = "test/impl_batch_runner_for_encode_runner.rs"]
mod tests;
