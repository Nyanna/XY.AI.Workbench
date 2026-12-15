use crate::c::decode_error::DecodeError;
use arrow::error::ArrowError;
use crate::c::decode_error::DecodeError::Data;

pub(crate) fn batch_error(e: ArrowError) -> DecodeError {
    Data(format!("unreadable row data: {e}"))
}
