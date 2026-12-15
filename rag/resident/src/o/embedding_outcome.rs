use crate::a::device_class::DeviceClass;
use crate::l::engine_step::EngineStep;
use crate::a::operation_kind::OperationKind;
use crate::d::ram_data::RamData;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::a::row_span::RowSpan;
use crate::n::embedding_contract::embedding_contract;
use crate::c::op_error::op_error;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;
use crate::a::operation_kind::OperationKind::Embedding;
use crate::d::ram_data::RamData::Floats;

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
    embedding_contract(step, dim, device)?;
    let mut values = Vec::with_capacity(span.rows * dim);
    for slot in rows.get(span.first_row..span.first_row + span.rows).unwrap_or(&[]) {
        match slot {
            Some(row) => values.extend_from_slice(row),
            None => return Err(missing.clone()),
        }
    }
    if values.len() != span.rows * dim {
        return Err(
            op_error(
                device,
                Embedding,
                "rows of the task are missing in the batch",
            ),
        );
    }
    Ok(Floats(values))
}
