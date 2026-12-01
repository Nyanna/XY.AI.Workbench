use crate::f::segment_writer::SegmentWriter;
use crate::a::slot_states::SlotStates;
use std::clone::Clone;
use std::sync::Arc;

impl SegmentWriter {
    pub(crate) fn states(&self) -> Arc<SlotStates> {
        Arc::clone(&self.states)
    }
}
