use crate::a::generation::Generation;
use crate::c::segment_spec::SegmentSpec;

impl SegmentSpec {
    pub(crate) fn generation(&self) -> Generation {
        self.generation
    }
}
