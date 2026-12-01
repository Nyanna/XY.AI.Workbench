use crate::c::bindings::Bindings;
use crate::b::entry_ref::EntryRef;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl SlotAssignment {
    pub(crate) fn unbind(&self, slot: SlotKernel) -> Result<Option<EntryRef>, SlotError> {
        if slot.0 >= self.slot_count {
            return Err(self.out_of_range(slot));
        }
        let mut guard = self.write();
        let previous = guard.forward.remove(&slot.0);
        if let Some(entry) = previous {
            guard.backward.remove(&entry);
        }
        Ok(previous)
    }
}
