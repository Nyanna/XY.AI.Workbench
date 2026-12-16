use crate::b::backend_error_memory::BackendErrorMemory;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::sink_error::SinkError;
use crate::d::staging_error::StagingError;
use crate::c::transfer_error::TransferError;
use std::fmt;

impl fmt::Display for DeviceTransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DeviceTransferError::Transfer(e) => write!(f, "{e}"),
            DeviceTransferError::GatherNoProgress => {
                f.write_str("Gather ohne Fortschritt")
            }
            DeviceTransferError::ArenaExhausted => f.write_str("Arena erschöpft"),
            DeviceTransferError::InvalidConfig => f.write_str("invalid transfer config"),
            DeviceTransferError::Backend(e) => write!(f, "{e}"),
            DeviceTransferError::Staging(e) => write!(f, "{e}"),
            DeviceTransferError::Sink(e) => write!(f, "{e}"),
        }
    }
}
