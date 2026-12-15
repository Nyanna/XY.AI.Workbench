use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use std::fmt;
use crate::c::top_k_error::TopKError::Mismatch;
use crate::c::top_k_error::TopKError::ScoreLen;
use crate::c::top_k_error::TopKError::Source;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for TopKError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Source(e) => write!(f, "source error: {e}"),
            ScoreLen { expected, got } => {
                write!(f, "score length mismatch: expected {expected}, got {got}")
            }
            Mismatch { what } => write!(f, "cannot merge: {what} differs"),
        }
    }
}
