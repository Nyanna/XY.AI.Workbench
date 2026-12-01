use crate::c::segment_view::SegmentView;
use crate::f::segment_writer::SegmentWriter;

impl SegmentWriter {
    pub(crate) fn free_slots(&self) -> u32 {
        self.view.slot_count().saturating_sub(self.used_slots())
    }
}

#[cfg(test)]
#[path = "test/impl_segment_writer_free_slots.rs"]
mod tests;
