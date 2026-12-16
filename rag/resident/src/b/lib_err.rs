use crate::a::adapter_error::AdapterError;
use std::string::ToString;

pub(crate) fn lib_err(e: candle_core::Error) -> AdapterError {
    AdapterError::Library(e.to_string())
}
