use crate::b::backend_error_memory::BackendErrorMemory;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::a::sink_error::SinkError;
use crate::d::staging_error::StagingError;
use crate::c::transfer_error::TransferError;
use std::fmt;
use crate::e::device_transfer_error::DeviceTransferError::ArenaExhausted;
use crate::e::device_transfer_error::DeviceTransferError::Backend;
use crate::e::device_transfer_error::DeviceTransferError::GatherNoProgress;
use crate::e::device_transfer_error::DeviceTransferError::InvalidConfig;
use crate::e::device_transfer_error::DeviceTransferError::Sink;
use crate::e::device_transfer_error::DeviceTransferError::Staging;
use crate::e::device_transfer_error::DeviceTransferError::Transfer;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for DeviceTransferError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Transfer(e) => write!(f, "{e}"),
            GatherNoProgress => {
                f.write_str("Gather ohne Fortschritt")
            }
            ArenaExhausted => f.write_str("Arena erschöpft"),
            InvalidConfig => f.write_str("invalid transfer config"),
            Backend(e) => write!(f, "{e}"),
            Staging(e) => write!(f, "{e}"),
            Sink(e) => write!(f, "{e}"),
        }
    }
}
