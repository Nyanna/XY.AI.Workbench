use crate::a::d_type::DType;
use crate::c::segment_view::SegmentView;

impl SegmentView {
    pub(crate) fn dtype(&self) -> DType {
        self.dtype
    }
}
