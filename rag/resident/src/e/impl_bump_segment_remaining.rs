use crate::d::bump_segment::BumpSegment;
use crate::c::segment::Segment;

impl BumpSegment {
    pub(crate) fn remaining(&self) -> u64 {
        self.segment.len - self.cursor
    }
}
