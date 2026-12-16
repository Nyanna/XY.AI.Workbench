use crate::b::resident_task_error::ResidentTaskError::Cancelled;
use crate::b::resident_task_error::ResidentTaskError::Contract;
use crate::b::resident_task_error::ResidentTaskError::Index;
use crate::b::resident_task_error::ResidentTaskError::Op;
use crate::b::resident_task_error::ResidentTaskError::Plan;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::device_kind::DeviceKind;
use crate::a::operation_kind::OperationKind;
use crate::b::resident_task_error::ResidentTaskError;
use std::fmt;

impl Display for ResidentTaskError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Plan(text) => write!(f, "planning failed: {text}"),
            Op { kind, device, reason } => {
                write!(f, "{kind:?} on {device:?} failed: {reason}")
            }
            Contract(text) => {
                write!(f, "operation data violates the I/O contract: {text}")
            }
            Index(text) => write!(f, "index error: {text}"),
            Cancelled => write!(f, "task cancelled"),
        }
    }
}
