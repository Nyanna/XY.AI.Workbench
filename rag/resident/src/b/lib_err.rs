use crate::a::adapter_error::AdapterError;
use crate::a::adapter_error::AdapterError::Library;
use candle_core::Error;
use std::string::ToString;

pub(crate) fn lib_err(e: Error) -> AdapterError {
    Library(e.to_string())
}
