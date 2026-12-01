use crate::c::pending_slot::PendingSlot;
use crate::f::segment_writer::SegmentWriter;
use crate::e::writer_state::WriterState;

impl SegmentWriter {
    pub(crate) fn pending_count(&self) -> usize {
        self.lock().pending.len()
    }
}
