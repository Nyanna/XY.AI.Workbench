use crate::a::stamp_error::StampError;
use std::fmt;
use crate::a::stamp_error::StampError::Exhausted;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for StampError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Exhausted => write!(f, "change stamp counter exhausted"),
        }
    }
}
