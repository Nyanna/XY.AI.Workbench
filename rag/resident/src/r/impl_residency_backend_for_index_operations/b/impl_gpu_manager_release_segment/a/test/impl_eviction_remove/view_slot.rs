use crate::a::d_type_d::DTypeD;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_slot::regionSlot;

pub(crate) fn viewSlot(slot_count: u32, region_len: u64) -> SegmentView {
    SegmentView::new(
        regionSlot(4096, region_len),
        slot_count,
        SlotClass::C32,
        4,
        DTypeD::F32,
        Generation(3),
        )
        .expect("view")
}
