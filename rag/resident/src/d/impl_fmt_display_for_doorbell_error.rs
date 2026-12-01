use crate::c::doorbell_error::DoorbellError;
use crate::b::event_error::EventError;
use std::fmt;

impl fmt::Display for DoorbellError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DoorbellError::Event(e) => write!(f, "doorbell batch event failed: {e}"),
            DoorbellError::Inconsistent { completed, acked } => {
                write!(f, "doorbell inconsistent: completed {completed} < acked {acked}")
            }
        }
    }
}
