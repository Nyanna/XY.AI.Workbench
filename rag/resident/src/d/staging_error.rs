use crate::b::backend_error_memory::BackendErrorMemory;
use crate::c::transfer_error::TransferError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StagingError {
    Exhausted,
    InvalidSlot,
    Transfer(TransferError),
    InvalidConfig,
    Backend(BackendErrorMemory),
}
