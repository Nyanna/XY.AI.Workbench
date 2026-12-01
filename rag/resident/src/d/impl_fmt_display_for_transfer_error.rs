use crate::b::event_error::EventError;
use crate::a::transfer_direction::TransferDirection;
use crate::c::transfer_error::TransferError;
use std::fmt;

impl fmt::Display for TransferError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} transfer failed: {}", self.direction, self.cause)
    }
}
