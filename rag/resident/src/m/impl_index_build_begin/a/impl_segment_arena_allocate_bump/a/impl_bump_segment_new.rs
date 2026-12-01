use crate::d::bump_segment::BumpSegment;
use crate::c::segment::Segment;

impl BumpSegment {
    pub(crate) fn new(segment: Segment) -> BumpSegment {
        BumpSegment { segment, cursor: 0 }
    }
}
