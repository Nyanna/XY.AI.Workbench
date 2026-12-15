use crate::a::addr::Addr;
use crate::a::arena_kind::ArenaKind;
use crate::a::d_type::DTypeD;
use crate::f::entry_address::EntryAddress;
use crate::a::generation::Generation;
use crate::b::map_error::MapError;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::tests::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::impl_slot_class_c32::tests::slot_bytes_address::SLOT_BYTESAddress;
use crate::a::segment_id::SegmentId;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::a::slot_states::SlotStates;
use std::option::Option::None;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::IndexSegments;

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
