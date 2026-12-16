use crate::c::doorbell_error::DoorbellError::Event;
use crate::c::doorbell_error::DoorbellError::Inconsistent;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::c::doorbell_error::DoorbellError;
use crate::b::event_error::EventError;
use std::fmt;

impl Display for DoorbellError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Event(e) => write!(f, "doorbell batch event failed: {e}"),
            Inconsistent { completed, acked } => {
                write!(f, "doorbell inconsistent: completed {completed} < acked {acked}")
            }
        }
    }
}
