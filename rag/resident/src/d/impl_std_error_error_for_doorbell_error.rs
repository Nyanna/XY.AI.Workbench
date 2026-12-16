use crate::c::doorbell_error::DoorbellError::Event;
use crate::c::doorbell_error::DoorbellError::Inconsistent;
use std::error::Error;
use crate::c::doorbell_error::DoorbellError;
use crate::b::event_error::EventError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl Error for DoorbellError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Event(e) => Some(e),
            Inconsistent { .. } => None,
        }
    }
}
