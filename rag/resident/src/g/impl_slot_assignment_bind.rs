use crate::c::slot_error::SlotError::EntryAlreadyBound;
use crate::c::slot_error::SlotError::SlotOccupied;
use crate::c::bindings::Bindings;
use crate::b::entry_ref::EntryRef;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl SlotAssignment {
    pub(crate) fn bind(&self, slot: SlotKernel, entry: EntryRef) -> Result<(), SlotError> {
        if slot.0 >= self.slot_count {
            return Err(self.out_of_range(slot));
        }
        let mut guard = self.write();
        if let Some(&current) = guard.forward.get(&slot.0) {
            return Err(SlotOccupied {
                slot: slot.0,
                entry: current,
            });
        }
        if let Some(&existing) = guard.backward.get(&entry) {
            return Err(EntryAlreadyBound {
                entry,
                slot: existing,
            });
        }
        guard.forward.insert(slot.0, entry);
        guard.backward.insert(entry, slot.0);
        Ok(())
    }
}
