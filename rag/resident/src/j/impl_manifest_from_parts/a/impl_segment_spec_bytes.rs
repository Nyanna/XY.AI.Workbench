use crate::c::segment_spec::SegmentSpec;

impl SegmentSpec {
    pub(crate) fn bytes(&self) -> u64 {
        self.bytes
    }
}
