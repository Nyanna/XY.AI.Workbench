use crate::b::backend_error_memory::BackendErrorMemory;
use crate::a::sink_error::SinkError;
use crate::d::staging_error::StagingError;
use crate::c::transfer_error::TransferError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum DeviceTransferError {
    /// Cancelled or panicked blocking task, or a failed event wait. The direction is always H2D.
    /// After a failed event wait the slot and the region stay quarantined (in flight and pending)
    /// until the event completes; later calls may fail at slot acquisition with the same cause.
    Transfer(TransferError),
    GatherNoProgress,
    ArenaExhausted,
    InvalidConfig,
    Backend(BackendErrorMemory),
    Staging(StagingError),
    Sink(SinkError),
}

#[cfg(test)]
#[path = "test/device_transfer_error.rs"]
mod tests;
