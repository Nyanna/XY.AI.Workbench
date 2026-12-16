use crate::c::decode_error::DecodeError::Data;
use crate::c::decode_error::DecodeError;
use arrow::array::Array;
use arrow::array::RecordBatch;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

pub(crate) fn column<'a, A: Array + 'static>(batch: &'a RecordBatch, name: &str) -> Result<&'a A, DecodeError> {
    let array = batch
        .column_by_name(name)
        .ok_or_else(|| Data(format!("missing column {name}")))?;
    let typed = array
        .as_any()
        .downcast_ref::<A>()
        .ok_or_else(|| Data(format!("column {name} has an unexpected type")))?;
    if typed.null_count() > 0 {
        return Err(Data(format!("column {name} contains nulls")));
    }
    Ok(typed)
}
