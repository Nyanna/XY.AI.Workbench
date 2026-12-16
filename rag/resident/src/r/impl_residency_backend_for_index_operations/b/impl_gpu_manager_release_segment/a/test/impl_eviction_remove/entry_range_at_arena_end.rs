use crate::a::addr::Addr;
use crate::a::d_type_d::DTypeD;
use crate::f::entry_address::EntryAddress;
use crate::a::generation::Generation;
use crate::b::map_error::MapError;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::slot_bytes_address::SLOT_BYTESAddress;
use crate::a::segment_id::SegmentId;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn entry_range_at_arena_end() {
    let region = RegionHandle::new(
        IndexSegments,
        u64::MAX - SLOT_BYTESAddress,
        SLOT_BYTESAddress,
        Generation(0),
        )
        .unwrap();
    let view = SegmentView::new(region, 1, SlotClass::C32, 4, DTypeD::F32, Generation(0))
        .unwrap();
    let states = Arc::new(SlotStates::new(&view));
    let assignment = Arc::new(SlotAssignment::fixed(&view, Addr(0)).unwrap());
    let e = EntryAddress::new(SegmentId(1), view, Addr(0), states, assignment).unwrap();
    assert_eq!(e.range().end, u64::MAX);
    assert_eq!(e.slot_at(u64::MAX), None);
}
