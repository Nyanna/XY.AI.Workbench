use crate::a::sink_error::SinkError;
use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for SinkError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "sink rejected segment: {}", self.0)
    }
}
