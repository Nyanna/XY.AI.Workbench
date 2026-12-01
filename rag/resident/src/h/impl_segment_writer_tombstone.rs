use crate::b::entry_ref::EntryRef;
use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::e::writer_state::WriterState;
use log::warn;
use std::option::Option::Some;
use std::result::Result::Err;

impl SegmentWriter {
    /// Hides the entry (valid bit cleared, data untouched). `true` if it had a valid slot.
    pub(crate) fn tombstone(&self, entry: EntryRef) -> bool {
        let _st = self.lock();
        let Some(slot) = self.assignment.slot_of_entry(entry) else {
            return false;
        };
        self.replaced_write().insert(slot.0, entry);
        if self.assignment.unbind(slot).is_err() {
            self.replaced_write().remove(&slot.0);
            return false;
        }
        if let Err(e) = self.states.invalidate(slot) {
            warn!("invalidate of slot {} failed: {e}", slot.0);
        }
        true
    }
}
