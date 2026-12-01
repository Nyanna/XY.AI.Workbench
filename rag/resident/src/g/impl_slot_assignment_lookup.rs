use crate::c::bindings::Bindings;
use crate::b::entry_ref::EntryRef;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use std::option::Option;

impl SlotAssignment {
    pub(crate) fn lookup(&self, slot: SlotKernel) -> Option<EntryRef> {
        self.read().forward.get(&slot.0).copied()
    }
}
