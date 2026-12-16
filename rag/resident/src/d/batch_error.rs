use crate::c::decode_error::DecodeError::Data;
use crate::c::decode_error::DecodeError;
use arrow::error::ArrowError;

pub(crate) fn batch_error(e: ArrowError) -> DecodeError {
    Data(format!("unreadable row data: {e}"))
}
