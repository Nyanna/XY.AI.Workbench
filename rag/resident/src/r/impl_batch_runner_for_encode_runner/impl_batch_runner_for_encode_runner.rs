use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::k::cpu_context::CpuContext;
use crate::j::cpu_subengine::CpuSubengine;
use crate::o::encode_runner::EncodeRunner;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::c::cpu_op_error::cpu_op_error;
use crate::r::impl_batch_runner_for_encode_runner::a::embed_batch::embed_batch::embed_batch;
use crate::a::panic_reason::panic_reason;
use crate::n::rows_step::rows_step;
use crate::a::launch::Launch::Finished;
use crate::a::operation_kind::OperationKind::Embedding;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::AsRef;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::mem::take;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::result::Result::Err;
use std::result::Result;

impl BatchRunner<ResidentStep> for EncodeRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {
    }

    fn run(&self, lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let ctx = CpuContext::new(&self.sub, lane);
        let embedding = batch
            .tasks
            .first()
            .is_some_and(|step| step.step.node.operation.kind() == Embedding);
        if !embedding {
            let steps = take(&mut batch.tasks);
            self.closer.run_each(steps, |step| rows_step(step, self.dimension));
            return Finished;
        }
        let view: &ExecBatch<ResidentStep> = batch;
        let outcomes = catch_unwind(AssertUnwindSafe(|| embed_batch(&ctx, view)))
            .unwrap_or_else(|payload| {
                let reason = panic_reason(payload.as_ref());
                view.tasks
                    .iter()
                    .map(|_| Err(cpu_op_error(Embedding, reason.clone())))
                    .collect()
            });
        let mut outcomes = outcomes.into_iter();
        for mut step in take(&mut batch.tasks) {
            let outcome = outcomes.next().unwrap_or_else(|| {
                Err(cpu_op_error(Embedding, "no result for the task"))
            });
            self.closer.close(&mut step, outcome);
        }
        Finished
    }
}
