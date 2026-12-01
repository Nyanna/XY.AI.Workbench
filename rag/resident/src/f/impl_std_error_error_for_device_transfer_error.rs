use crate::b::backend_error_memory::BackendErrorMemory;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::sink_error::SinkError;
use crate::d::staging_error::StagingError;
use crate::c::transfer_error::TransferError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for DeviceTransferError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DeviceTransferError::Transfer(e) => Some(e),
            DeviceTransferError::Backend(e) => Some(e),
            DeviceTransferError::Staging(e) => Some(e),
            DeviceTransferError::Sink(e) => Some(e),
            _ => None,
        }
    }
}
