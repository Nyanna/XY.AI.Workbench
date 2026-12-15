use crate::a::adapter_error::AdapterError;
use std::string::ToString;
use candle_core::Error;
use crate::a::adapter_error::AdapterError::Library;

pub(crate) fn lib(e: Error) -> AdapterError {
    Library(e.to_string())
}
