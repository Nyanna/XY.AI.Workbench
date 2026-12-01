use crate::c::bindings::Bindings;
use crate::b::entry_ref::EntryRef;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use std::option::Option;

impl SlotAssignment {
    pub(crate) fn slot_of_entry(&self, entry: EntryRef) -> Option<SlotKernel> {
        self.read().backward.get(&entry).copied().map(SlotKernel)
    }
}
