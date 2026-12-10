use crate::b::batch_info::BatchInfo;
use crate::k::batch_probe::BatchProbe;
use crate::g::chain_input::ChainInput;
use crate::j::engine_payload::EnginePayload;
use crate::h::op_meta::OpMeta;
use crate::g::operation_node::OperationNode;
use crate::h::planned_operation::PlannedOperation;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::k::batch_info_for::batch_info_for;
use std::sync::Arc;

/// Sets the batch information of follow-up steps, so that Embedding steps batch by token length.
pub(crate) fn resident_batch_probe() -> BatchProbe<ResidentTask, ResidentTaskError> {
    Arc::new(|payload: &EnginePayload<ResidentTask, ResidentTaskError>| {
        batch_info_for(&payload.node.operation, &payload.node.input)
    })
}
