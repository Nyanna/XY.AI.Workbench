use crate::b::event_error::EventError;
use crate::c::slot_error::SlotError;
use crate::d::write_error::WriteError;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for WriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            WriteError::Event(e) => Some(e),
            WriteError::Slot(e) => Some(e),
            _ => None,
        }
    }
}
