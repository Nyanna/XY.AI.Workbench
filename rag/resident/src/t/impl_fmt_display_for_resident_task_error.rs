use crate::t::resident_task_error::ResidentTaskError;
use std::fmt;

impl fmt::Display for ResidentTaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ResidentTaskError::Plan(text) => write!(f, "planning failed: {text}"),
            ResidentTaskError::Op { kind, device, reason } => {
                write!(f, "{kind:?} on {device:?} failed: {reason}")
            }
            ResidentTaskError::Contract(text) => {
                write!(f, "operation data violates the I/O contract: {text}")
            }
            ResidentTaskError::Index(text) => write!(f, "index error: {text}"),
            ResidentTaskError::Cancelled => write!(f, "task cancelled"),
        }
    }
}

#[cfg(test)]
#[path = "test/impl_fmt_display_for_resident_task_error.rs"]
mod tests;
