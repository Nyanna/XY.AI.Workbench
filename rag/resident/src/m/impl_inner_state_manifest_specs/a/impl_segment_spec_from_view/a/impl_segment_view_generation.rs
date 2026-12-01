use crate::a::generation::Generation;
use crate::c::segment_view::SegmentView;

impl SegmentView {
    /// Segment generation; independent of the region's own generation.
    pub(crate) fn generation(&self) -> Generation {
        self.generation
    }
}
