use crate::c::decode_error::DecodeError;
use crate::c::decode_error::DecodeError::Data;
use parquet::errors::ParquetError;

pub(crate) fn reader_error(e: ParquetError) -> DecodeError {
    Data(format!("unreadable row data: {e}"))
}
