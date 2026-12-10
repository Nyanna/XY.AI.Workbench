use crate::f::batch_runner::BatchRunner;
use crate::g::chain_input::ChainInput;
use crate::l::engine_step::EngineStep;
use crate::b::event_error::EventError;
use crate::b::exec_batch::ExecBatch;
use crate::g::index_store::IndexStore;
use crate::e::lane::Lane;
use crate::a::launch::Launch;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::o::score_runner::ScoreRunner;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::r::impl_batch_runner_for_score_runner::a::similarity_step::similarity_step::similarity_step;
use crate::n::top_k_step::top_k_step;
use std::result::Result;

impl BatchRunner<ResidentStep> for ScoreRunner {
    fn collect(
        &self,
        _lane: &mut Lane,
        _batch: ExecBatch<ResidentStep>,
        _result: Result<(), EventError>,
    ) {
    }

    fn run(&self, _lane: &mut Lane, batch: &mut ExecBatch<ResidentStep>) -> Launch {
        let steps = std::mem::take(&mut batch.tasks);
        self.closer.run_each(steps, |step| match step.step.node.operation.kind() {
            OperationKind::TopK => top_k_step(step),
            _ => similarity_step(&self.store, step),
        });
        Launch::Finished
    }
}
