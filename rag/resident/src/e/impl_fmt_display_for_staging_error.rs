use crate::b::backend_error_memory::BackendErrorMemory;
use crate::d::staging_error::StagingError;
use crate::c::transfer_error::TransferError;
use std::fmt;
use crate::d::staging_error::StagingError::Backend;
use crate::d::staging_error::StagingError::Exhausted;
use crate::d::staging_error::StagingError::InvalidConfig;
use crate::d::staging_error::StagingError::InvalidSlot;
use crate::d::staging_error::StagingError::Transfer;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for StagingError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Exhausted => write!(f, "staging ring exhausted"),
            InvalidSlot => write!(f, "invalid staging slot"),
            Transfer(e) => write!(f, "{}", e),
            InvalidConfig => write!(f, "invalid staging configuration"),
            Backend(e) => write!(f, "{}", e),
        }
    }
}
