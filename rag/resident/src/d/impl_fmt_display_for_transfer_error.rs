use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::b::event_error::EventError;
use crate::a::transfer_direction::TransferDirection;
use crate::c::transfer_error::TransferError;
use std::fmt;

impl Display for TransferError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "{:?} transfer failed: {}", self.direction, self.cause)
    }
}
