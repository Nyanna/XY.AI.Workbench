use crate::a::d_type::DType;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::region_slot::regionSlot;

pub(crate) fn viewSlot(slot_count: u32, region_len: u64) -> SegmentView {
    SegmentView::new(
        regionSlot(4096, region_len),
        slot_count,
        SlotClass::C32,
        4,
        DType::F32,
        Generation(3),
        )
        .expect("view")
}
