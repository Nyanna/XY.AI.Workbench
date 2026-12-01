use crate::d::bump_segment::BumpSegment;

impl BumpSegment {
    pub(crate) fn written(&self) -> u64 {
        self.cursor
    }
}
