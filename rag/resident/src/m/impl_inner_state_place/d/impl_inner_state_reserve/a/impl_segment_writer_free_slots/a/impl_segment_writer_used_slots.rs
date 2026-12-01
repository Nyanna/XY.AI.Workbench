use crate::f::segment_writer::SegmentWriter;
use crate::e::writer_state::WriterState;

impl SegmentWriter {
    pub(crate) fn used_slots(&self) -> u32 {
        self.lock().cursor
    }
}
