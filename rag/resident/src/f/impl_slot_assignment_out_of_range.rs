use crate::c::slot_error::SlotError::SlotOutOfRange;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;

impl SlotAssignment {
    pub(crate) fn out_of_range(&self, slot: SlotKernel) -> SlotError {
        SlotOutOfRange {
            slot: slot.0,
            count: self.slot_count,
        }
    }
}
