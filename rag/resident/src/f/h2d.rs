use crate::e::device_transfer_error::DeviceTransferError::Transfer;
use crate::e::device_transfer_error::DeviceTransferError;
use crate::b::event_error::EventError;
use crate::a::transfer_direction::TransferDirection;
use crate::c::transfer_error::TransferError;

pub(crate) fn h2d(cause: EventError) -> DeviceTransferError {
    Transfer(TransferError {
        direction: TransferDirection::H2D,
        cause,
    })
}
