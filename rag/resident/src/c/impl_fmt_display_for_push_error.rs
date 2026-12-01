use crate::b::push_error::PushError;
use crate::a::queue_error::QueueError;
use std::fmt;

impl<T> fmt::Display for PushError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.error {
            QueueError::Full => f.write_str("queue full"),
        }
    }
}
