use crate::c::slot_error::SlotError;
use crate::d::write_error::WriteError;
use std::convert::From;

impl From<SlotError> for WriteError {
    fn from(e: SlotError) -> Self {
        WriteError::Slot(e)
    }
}
