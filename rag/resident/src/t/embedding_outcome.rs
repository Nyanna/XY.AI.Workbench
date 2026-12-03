use crate::a::operation_kind::OperationKind;
use crate::a::row_span::RowSpan;
use crate::d::ram_data::RamData;
use crate::f::step_output::StepOutput;
use crate::t::device_class::DeviceClass;
use crate::t::op_error::op_error;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_input::step_input;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::vec::Vec;

/// Output of one Embedding step of an encoded batch: the rows of its span, checked against the
/// step's contract. A row that was not encoded fails the step with `missing`.
pub(crate) fn embedding_outcome(
    step: &ResidentStep,
    span: RowSpan,
    rows: &[Option<Vec<f32>>],
    dim: usize,
    device: DeviceClass,
    missing: &ResidentTaskError,
) -> Result<RamData, ResidentTaskError> {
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
    let mut values = Vec::with_capacity(span.rows * dim);
    for slot in rows.get(span.first_row..span.first_row + span.rows).unwrap_or(&[]) {
        match slot {
            Some(row) => values.extend_from_slice(row),
            None => return Err(missing.clone()),
        }
    }
    if values.len() != span.rows * dim {
        return Err(op_error(device, OperationKind::Embedding, "rows of the task are missing in the batch"));
    }
    Ok(RamData::Floats(values))
}
