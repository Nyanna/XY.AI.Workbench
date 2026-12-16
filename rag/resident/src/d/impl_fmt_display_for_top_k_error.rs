use crate::b::source_error_query::SourceErrorQuery;
use crate::c::top_k_error::TopKError;
use std::fmt;

impl fmt::Display for TopKError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TopKError::Source(e) => write!(f, "source error: {e}"),
            TopKError::ScoreLen { expected, got } => {
                write!(f, "score length mismatch: expected {expected}, got {got}")
            }
            TopKError::Mismatch { what } => write!(f, "cannot merge: {what} differs"),
        }
    }
}
