use crate::c::segment_spec::SegmentSpec;

impl SegmentSpec {
    pub(crate) fn slot_stride(&self) -> u32 {
        self.slot_stride
    }
}
