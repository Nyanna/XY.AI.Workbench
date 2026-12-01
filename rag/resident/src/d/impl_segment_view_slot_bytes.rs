use crate::c::segment_view::SegmentView;

impl SegmentView {
    /// Slot stride in bytes.
    pub(crate) fn slot_bytes(&self) -> u32 {
        self.slot_bytes
    }
}
