use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use crate::c::slot_error::SlotError::SlotOutOfRange;

impl SlotStates {
    pub(crate) fn check(&self, slot: SlotKernel) -> Result<usize, SlotError> {
        if slot.0 >= self.slot_count {
            return Err(SlotOutOfRange {
                slot: slot.0,
                count: self.slot_count,
            });
        }
        Ok(slot.0 as usize)
    }
}
