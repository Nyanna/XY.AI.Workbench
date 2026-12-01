use crate::c::doorbell_error::DoorbellError;
use crate::b::event_error::EventError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for DoorbellError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            DoorbellError::Event(e) => Some(e),
            DoorbellError::Inconsistent { .. } => None,
        }
    }
}
