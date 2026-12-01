use crate::d::bump_segment::BumpSegment;
use crate::c::segment::Segment;

impl BumpSegment {
    pub(crate) fn into_parts(self) -> (Segment, u64) {
        (self.segment, self.cursor)
    }
}
