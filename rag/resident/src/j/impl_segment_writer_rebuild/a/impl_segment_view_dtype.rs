use crate::a::d_type_d::DTypeD;
use crate::c::segment_view::SegmentView;

impl SegmentView {
    pub(crate) fn dtype(&self) -> DTypeD {
        self.dtype
    }
}
