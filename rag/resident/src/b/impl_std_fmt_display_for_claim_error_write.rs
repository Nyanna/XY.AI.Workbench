use crate::a::claim_error_write::ClaimErrorWrite::LengthMismatch;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::claim_error_write::ClaimErrorWrite;

impl Display for ClaimErrorWrite {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            LengthMismatch { lens, out } => {
                write!(f, "group claim length mismatch: {lens} lengths, {out} outputs")
            }
        }
    }
}
