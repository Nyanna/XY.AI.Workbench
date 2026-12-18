use crate::g::chain_input::ChainInput;
use crate::h::cpu_scoring_calibration::CpuScoringCalibration;
use crate::l::engine_step::EngineStep;
use crate::b::exec_batch::ExecBatch;
use crate::g::index_store::IndexStore;
use crate::a::launch::Launch;
use crate::h::op_meta::OpMeta;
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
use crate::o::similarity_step_with::similarity_step_with::similarity_step_with;
use crate::n::top_k_step::top_k_step;
use crate::a::launch::Launch::Finished;
use crate::a::operation_kind::OperationKind::TopK;
use std::mem::take;
use std::option::Option;
pub(crate) fn run_scoring(
    runner: &ScoreRunner,
    batch: &mut ExecBatch<ResidentStep>,
    calibration: Option<&CpuScoringCalibration>,
) -> Launch {
    let steps = take(&mut batch.tasks);
    runner
        .closer
        .run_each(
            steps,
            |step| match step.step.node.operation.kind() {
                TopK => top_k_step(step),
                _ => similarity_step_with(runner.store.as_ref(), step, calibration),
            },
        );
    Finished
}
