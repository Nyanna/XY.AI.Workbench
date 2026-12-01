use crate::a::profile_error::ProfileError;
use std::fmt;

impl fmt::Display for ProfileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProfileError::InvalidThreshold(v) => {
                write!(f, "invalid merge threshold: {v} (must be finite and >= 0)")
            }
        }
    }
}
