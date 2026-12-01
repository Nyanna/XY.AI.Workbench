use crate::c::segment_spec::SegmentSpec;

impl SegmentSpec {
    pub(crate) fn slot_count(&self) -> u32 {
        self.slot_count
    }
}
