use crate::c::slot_error::SlotError;
use crate::d::write_error::WriteError;
use std::convert::From;
use crate::d::write_error::WriteError::Slot;

impl From<SlotError> for WriteError {
    fn from(e: SlotError) -> Self {
        Slot(e)
    }
}
