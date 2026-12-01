use crate::f::segment_writer::SegmentWriter;
use crate::e::slot_assignment::SlotAssignment;
use std::clone::Clone;
use std::sync::Arc;

impl SegmentWriter {
    pub(crate) fn assignment(&self) -> Arc<SlotAssignment> {
        Arc::clone(&self.assignment)
    }
}
