use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::cpu_op_error::cpu_op_error;
use crate::t::l2_normalize_rows::l2_normalize_rows;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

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
    let Some(StepOutput::Ram(RamData::Floats(values))) = step_input(&step.step.node.input) else {
        return Err(ResidentTaskError::Contract(format!("{kind:?} expects rows of floats")));
    };
    if dim == 0 || values.len() % dim != 0 {
        return Err(ResidentTaskError::Contract(format!(
            "{kind:?}: {} values are not rows of {dim}",
            values.len()
        )));
    }
    let mut rows = values.clone();
    if kind == OperationKind::L2Normalization {
        l2_normalize_rows(&mut rows, dim);
    }
    Ok(RamData::Floats(rows))
}
