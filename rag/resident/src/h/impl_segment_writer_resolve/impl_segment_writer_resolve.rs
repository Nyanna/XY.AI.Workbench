use crate::b::entry_ref::EntryRef;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_kernel::SlotKernel;
use std::option::Option;

impl SegmentWriter {
    /// Current binding of the slot, else the replaced or hidden entry.
    pub(crate) fn resolve(&self, slot: SlotKernel) -> Option<EntryRef> {
        self.assignment
            .lookup(slot)
            .or_else(|| self.replaced_read().get(&slot.0).copied())
    }
}
