use crate::a::segment_id::SegmentId;
use crate::c::segment_spec::SegmentSpec;

impl SegmentSpec {
    pub(crate) fn id(&self) -> SegmentId {
        self.id
    }
}
