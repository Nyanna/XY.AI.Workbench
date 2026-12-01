use crate::d::bump_segment::BumpSegment;
use crate::c::segment::Segment;

impl BumpSegment {
    pub(crate) fn segment(&self) -> &Segment {
        &self.segment
    }
}
