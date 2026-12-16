use crate::c::max_sim_error::MaxSimError::InvalidDim;
use crate::c::max_sim_error::MaxSimError::Launch;
use crate::c::max_sim_error::MaxSimError::Mismatch;
use crate::c::max_sim_error::MaxSimError::Shape;
use crate::c::max_sim_error::MaxSimError::Source;
use crate::c::max_sim_error::MaxSimError::Unavailable;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::c::max_sim_error::MaxSimError;
use crate::b::source_error_query::SourceErrorQuery;
use std::fmt;

impl Display for MaxSimError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Unavailable(s) => write!(f, "max-sim unavailable: {s}"),
            Source(e) => write!(f, "invalid slot range: {e}"),
            InvalidDim => write!(f, "dim must be greater than zero"),
            Shape { what, index, len, dim } => {
                write!(f, "{what} {index} has length {len}, not divisible by {dim}")
            }
            Mismatch(s) => write!(f, "document mismatch: {s}"),
            Launch(s) => write!(f, "max-sim launch failed: {s}"),
        }
    }
}
