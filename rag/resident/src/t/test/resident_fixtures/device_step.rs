use crate::a::operation_kind::OperationKind;
use crate::a::task_id::TaskId;
use crate::b::task_context::TaskContext;
use crate::g::chain_input::ChainInput;
use crate::g::operation_node::OperationNode;
use crate::i::step_payload::StepPayload;
use crate::k::step_sink::StepSink;
use crate::l::engine_step::EngineStep;
use crate::l::late_sink::LateSink;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_engine_types::ResidentTaskHandle;
use crate::t::resident_fixtures::plan_steps::plan_steps;
use crate::t::resident_fixtures::task_handle::task_handle;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use std::sync::Arc;

/// Like `single_step`, with the step's `materialize` flag chosen by the caller.
pub(crate) fn device_step(
    data: &ResidentTask,
    id: TaskId,
    kind: OperationKind,
    input: ChainInput,
    materialize: bool,
) -> (ResidentStep, ResidentTaskHandle) {
    let planned = plan_steps(data, id)
        .into_iter()
        .map(|step| step.planned)
        .find(|planned| planned.kind() == kind)
        .expect("the operation kind is not planned for the task");
    let task = task_handle(data.clone());
    assert!(task.claim().is_ok());
    let node = OperationNode::new(id, planned, input, materialize, task.clone());
    let sink: Arc<StepSink<ResidentTask, ResidentTaskError>> = Arc::new(LateSink::new());
    let step = EngineStep { step: StepPayload::new(node, TaskContext::new(id, 3, 1), Vec::new()), sink };
    (step, task)
}
