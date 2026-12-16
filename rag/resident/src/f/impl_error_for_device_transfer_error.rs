use crate::b::backend_error_memory::BackendErrorMemory;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::sink_error::SinkError;
use crate::d::staging_error::StagingError;
use crate::c::transfer_error::TransferError;
use crate::e::device_transfer_error::DeviceTransferError::Backend;
use crate::e::device_transfer_error::DeviceTransferError::Sink;
use crate::e::device_transfer_error::DeviceTransferError::Staging;
use crate::e::device_transfer_error::DeviceTransferError::Transfer;
use std::error::Error;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for DeviceTransferError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Transfer(e) => Some(e),
            Backend(e) => Some(e),
            Staging(e) => Some(e),
            Sink(e) => Some(e),
            _ => None,
        }
    }
}
