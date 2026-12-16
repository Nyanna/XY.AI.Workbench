use crate::g::chain_input::ChainInput;
use crate::b::claim_error_task::ClaimErrorTask;
use crate::l::engine_step::EngineStep;
use crate::l::late_sink::LateSink;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::i::plan_step::PlanStep;
use crate::h::planned_operation::PlannedOperation;
use crate::h::planned_step::PlannedStep;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::g::resident_task_handle::ResidentTaskHandle;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::k::step_sink::StepSink;
use crate::f::task::Task;
use crate::b::task_context::TaskContext;
use crate::a::task_id::TaskId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::plan_steps::plan_steps;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::task_handle::task_handle;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::sync::Arc;
use std::vec::Vec;

/// The planned `kind` step of `data` as the only step of a claimed task; finishing it
/// completes the task with the step's output.
pub(crate) fn single_step(
    data: &ResidentTask,
    id: TaskId,
    kind: OperationKind,
    input: ChainInput,
) -> (ResidentStep, ResidentTaskHandle) {
    let planned = plan_steps(data, id)
        .into_iter()
        .map(|step| step.planned)
        .find(|planned| planned.kind() == kind)
        .expect("the operation kind is not planned for the task");
    let task = task_handle(data.clone());
    assert!(task.claim().is_ok());
    let node = OperationNode::new(id, planned, input, true, task.clone());
    let sink: Arc<StepSink<ResidentTask, ResidentTaskError>> = Arc::new(LateSink::new());
    let step = EngineStep { step: StepPayload::new(node, TaskContext::new(id, 3, 1), Vec::new()), sink };
    (step, task)
}
