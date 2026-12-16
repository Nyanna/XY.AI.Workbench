use crate::a::d_type_d::DTypeD;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_with::view_with;

pub(crate) fn viewSegment(slot_count: u32) -> SegmentView {
    view_with(slot_count, SlotClass::C32, 4, DTypeD::F32)
}
