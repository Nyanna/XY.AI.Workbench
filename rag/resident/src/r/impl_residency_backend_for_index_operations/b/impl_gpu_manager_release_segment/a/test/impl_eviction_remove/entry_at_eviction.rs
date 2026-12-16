use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use crate::f::entry_address::EntryAddress;
use crate::a::generation::Generation;
use crate::b::map_error::MapError;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::seg_len::SEG_LEN;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::slot_bytes_eviction::SLOT_BYTESEviction;
use crate::a::segment_id::SegmentId;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_states::SlotStates;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use std::sync::Arc;

pub(crate) fn entry_atEviction(id: u64) -> EntryAddress {
    let offset = (id + 1) * SEG_LEN;
    let region = RegionHandle::new(
        IndexSegments,
        offset,
        SLOT_BYTESEviction,
        Generation(1),
        )
        .unwrap();
    let view = SegmentView::new(region, 1, SlotClass::C32, 4, DTypeD::F32, Generation(1))
        .unwrap();
    let states = Arc::new(SlotStates::new(&view));
    let assignment = Arc::new(SlotAssignment::fixed(&view, Addr(offset)).unwrap());
    EntryAddress::new(SegmentId(id), view, Addr(offset), states, assignment).unwrap()
}
