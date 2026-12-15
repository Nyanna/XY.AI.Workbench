use crate::g::chain_input::ChainInput;
use crate::a::device_class::DeviceClass;
use crate::l::engine_step::EngineStep;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::g::operation_node::OperationNode;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::c::op_error::op_error;
use crate::h::step_input::step_input;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::b::resident_task_error::ResidentTaskError::Contract;

/// Checks an Embedding step of an encoded batch against its contract: kind, token input and the
/// dimension the encoder yields.
pub(crate) fn embedding_contract(
    step: &ResidentStep,
    dim: usize,
    device: DeviceClass,
) -> Result<(), ResidentTaskError> {
    let op = &step.step.node.operation;
    if op.kind() != Embedding {
        return Err(op_error(device, op.kind(), "joined an Embedding batch"));
    }
    if !matches!(
        step_input(&step.step.node.input),
        Some(StepOutput::Ram(RamData::TokenSequences(_)))
    ) {
        return Err(Contract("Embedding expects token sequences".to_string()));
    }
    if let Some(expected) = op.descriptor.params.dimension.filter(|d| *d != dim) {
        return Err(Contract(format!(
            "Embedding expects dimension {expected}, the encoder yields {dim}"
        )));
    }
    Ok(())
}
