use crate::a::enqueue_error::EnqueueError;
use std::fmt;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for EnqueueError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "enqueue failed: {}", self.0)
    }
}
