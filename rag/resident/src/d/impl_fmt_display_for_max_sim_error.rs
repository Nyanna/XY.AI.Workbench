use crate::c::max_sim_error::MaxSimError;
use crate::b::source_error_query::SourceErrorQuery;
use std::fmt;

impl fmt::Display for MaxSimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MaxSimError::Unavailable(s) => write!(f, "max-sim unavailable: {s}"),
            MaxSimError::Source(e) => write!(f, "invalid slot range: {e}"),
            MaxSimError::InvalidDim => write!(f, "dim must be greater than zero"),
            MaxSimError::Shape { what, index, len, dim } => {
                write!(f, "{what} {index} has length {len}, not divisible by {dim}")
            }
            MaxSimError::Mismatch(s) => write!(f, "document mismatch: {s}"),
            MaxSimError::Launch(s) => write!(f, "max-sim launch failed: {s}"),
        }
    }
}
