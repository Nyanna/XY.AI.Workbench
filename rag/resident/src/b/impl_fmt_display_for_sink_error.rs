use crate::a::sink_error::SinkError;
use std::fmt;

impl fmt::Display for SinkError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "sink rejected segment: {}", self.0)
    }
}
