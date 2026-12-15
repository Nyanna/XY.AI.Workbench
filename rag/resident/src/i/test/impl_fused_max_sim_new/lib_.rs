use crate::a::adapter_error::AdapterError;
use candle_core::Error;
use std::string::ToString;

pub(crate) fn lib(e: Error) -> AdapterError {
    Library(e.to_string())
}
