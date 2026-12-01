use crate::b::event_error::EventError;
use crate::a::transfer_direction::TransferDirection;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct TransferError {
    pub(crate) direction: TransferDirection,
    pub(crate) cause: EventError,
}
