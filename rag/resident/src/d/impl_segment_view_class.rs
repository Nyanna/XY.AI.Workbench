use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;

impl SegmentView {
    pub(crate) fn class(&self) -> SlotClass {
        self.class
    }
}
