use crate::b::backend_error_memory::BackendErrorMemory;
use std::convert::Into;
use std::string::String;

pub(crate) fn unavailableGpu(reason: impl Into<String>) -> BackendErrorMemory {
    BackendErrorMemory::DeviceMemoryUnavailable(reason.into())
}
