use crate::a::adapter_error::AdapterError;
use crate::b::backend_error_memory::BackendErrorMemory;
use std::convert::From;
use crate::b::backend_error_memory::BackendErrorMemory::Adapter;

impl From<AdapterError> for BackendErrorMemory {
    fn from(e: AdapterError) -> Self {
        Adapter(e)
    }
}
