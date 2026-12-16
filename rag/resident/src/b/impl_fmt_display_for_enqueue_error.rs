use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::enqueue_error::EnqueueError;
use std::fmt;

impl Display for EnqueueError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        write!(f, "enqueue failed: {}", self.0)
    }
}
