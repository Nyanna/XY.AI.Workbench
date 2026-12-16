use crate::a::d_type_d::DTypeD;
use crate::a::generation::Generation;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_view::SegmentView;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::region_segment::regionSegment;

pub(crate) fn view_with(slot_count: u32, class: SlotClass, dim: u32, dtype: DTypeD) -> SegmentView {
    SegmentView::new(regionSegment(1 << 22), slot_count, class, dim, dtype, Generation(2))
        .expect("view")
}
