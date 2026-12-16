use crate::a::index_id::IndexId;
use crate::b::manager_error::ManagerError;
use std::fmt;

impl fmt::Display for ManagerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ManagerError::IndexUnavailable { index_id } => {
                write!(f, "no index attached for {index_id}")
            }
            ManagerError::InitFailed { index_id, reason } => {
                write!(f, "initialization failed for {index_id}: {reason}")
            }
        }
    }
}
