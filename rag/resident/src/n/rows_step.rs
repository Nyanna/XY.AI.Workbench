use crate::g::chain_input::ChainInput;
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
use crate::c::cpu_op_error::cpu_op_error;
use crate::a::l2_normalize_rows::l2_normalize_rows;
use crate::h::step_input::step_input;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::a::operation_kind::OperationKind::L2Normalization;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::d::ram_data::RamData::Floats;
use crate::f::step_output::StepOutput::Ram;

/// Pooling (identity on the pooled encoder rows) and L2Normalization (unit rows).
/// `dimension` applies to steps whose parameters carry none.
pub(crate) fn rows_step(step: &ResidentStep, dimension: usize) -> Result<RamData, ResidentTaskError> {
    let op = &step.step.node.operation;
    let kind = op.kind();
    if !matches!(kind, OperationKind::Pooling | OperationKind::L2Normalization) {
        return Err(cpu_op_error(
            kind,
            "the encoder resource runs Embedding, Pooling and L2Normalization only",
        ));
    }
    let dim = op.descriptor.params.dimension.unwrap_or(dimension);
    let Some(Ram(Floats(values))) = step_input(&step.step.node.input) else {
        return Err(Contract(format!("{kind:?} expects rows of floats")));
    };
    if dim == 0 || values.len() % dim != 0 {
        return Err(Contract(format!(
            "{kind:?}: {} values are not rows of {dim}",
            values.len()
        )));
    }
    let mut rows = values.clone();
    if kind == L2Normalization {
        l2_normalize_rows(&mut rows, dim);
    }
    Ok(Floats(rows))
}
