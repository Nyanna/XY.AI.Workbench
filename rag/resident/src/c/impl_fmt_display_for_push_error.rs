use crate::b::push_error::PushError;
use crate::a::queue_error::QueueError;
use std::fmt;
use crate::a::queue_error::QueueError::Full;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl<T> Display for PushError<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self.error {
            Full => f.write_str("queue full"),
        }
    }
}
