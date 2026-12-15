use crate::b::backend_error_memory::BackendErrorMemory;
use std::convert::Into;
use std::string::String;
use crate::b::backend_error_memory::BackendErrorMemory::DeviceMemoryUnavailable;

pub(crate) fn unavailableGpu(reason: impl Into<String>) -> BackendErrorMemory {
    DeviceMemoryUnavailable(reason.into())
}
