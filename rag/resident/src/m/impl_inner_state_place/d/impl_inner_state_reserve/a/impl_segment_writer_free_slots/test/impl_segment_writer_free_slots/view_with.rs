use crate::a::d_type::DType;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
#[cfg(test)]
use crate::m::impl_inner_state_place::d::impl_inner_state_reserve::a::impl_segment_writer_free_slots::impl_segment_writer_free_slots::tests::region_segment::regionSegment;

pub(crate) fn view_with(slot_count: u32, class: SlotClass, dim: u32, dtype: DType) -> SegmentView {
    SegmentView::new(regionSegment(1 << 22), slot_count, class, dim, dtype, Generation(2))
        .expect("view")
}
