use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::device_class::DeviceClass;
use crate::t::op_error::op_error;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;

/// Checks an Embedding step of an encoded batch against its contract: kind, token input and the
/// dimension the encoder yields.
pub(crate) fn embedding_contract(
    step: &ResidentStep,
    dim: usize,
    device: DeviceClass,
) -> Result<(), ResidentTaskError> {
    let op = &step.step.node.operation;
    if op.kind() != OperationKind::Embedding {
        return Err(op_error(device, op.kind(), "joined an Embedding batch"));
    }
    if !matches!(
        step_input(&step.step.node.input),
        Some(StepOutput::Ram(RamData::TokenSequences(_)))
    ) {
        return Err(ResidentTaskError::Contract("Embedding expects token sequences".to_string()));
    }
    if let Some(expected) = op.descriptor.params.dimension.filter(|d| *d != dim) {
        return Err(ResidentTaskError::Contract(format!(
            "Embedding expects dimension {expected}, the encoder yields {dim}"
        )));
    }
    Ok(())
}
