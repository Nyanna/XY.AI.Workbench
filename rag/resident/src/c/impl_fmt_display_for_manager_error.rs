use crate::b::manager_error::ManagerError::IndexUnavailable;
use crate::b::manager_error::ManagerError::InitFailed;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::index_id::IndexId;
use crate::b::manager_error::ManagerError;
use std::fmt;

impl Display for ManagerError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            IndexUnavailable { index_id } => {
                write!(f, "no index attached for {index_id}")
            }
            InitFailed { index_id, reason } => {
                write!(f, "initialization failed for {index_id}: {reason}")
            }
        }
    }
}
