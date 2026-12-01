use crate::a::stamp_error::StampError;
use std::fmt;

impl fmt::Display for StampError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StampError::Exhausted => write!(f, "change stamp counter exhausted"),
        }
    }
}
