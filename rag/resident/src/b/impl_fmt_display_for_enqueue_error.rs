use crate::a::enqueue_error::EnqueueError;
use std::fmt;

impl fmt::Display for EnqueueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "enqueue failed: {}", self.0)
    }
}
