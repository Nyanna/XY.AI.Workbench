use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::sink_error::SinkError;
use std::fmt;

impl Display for SinkError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "sink rejected segment: {}", self.0)
    }
}
