use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::staging_error::StagingError;
use crate::c::transfer_error::TransferError;
use std::fmt;

impl fmt::Display for StagingError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StagingError::Exhausted => write!(f, "staging ring exhausted"),
            StagingError::InvalidSlot => write!(f, "invalid staging slot"),
            StagingError::Transfer(e) => write!(f, "{}", e),
            StagingError::InvalidConfig => write!(f, "invalid staging configuration"),
            StagingError::Backend(e) => write!(f, "{}", e),
        }
    }
}
