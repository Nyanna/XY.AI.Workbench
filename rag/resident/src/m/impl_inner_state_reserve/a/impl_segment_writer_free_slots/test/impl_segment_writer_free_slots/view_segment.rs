use crate::a::d_type_d::DTypeD;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::m::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::view_with::view_with;

pub(crate) fn viewSegment(slot_count: u32) -> SegmentView {
    view_with(slot_count, SlotClass::C32, 4, DTypeD::F32)
}
