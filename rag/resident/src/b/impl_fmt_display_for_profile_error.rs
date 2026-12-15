use crate::a::profile_error::ProfileError;
use std::fmt;
use crate::a::profile_error::ProfileError::InvalidThreshold;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for ProfileError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            InvalidThreshold(v) => {
                write!(f, "invalid merge threshold: {v} (must be finite and >= 0)")
            }
        }
    }
}
