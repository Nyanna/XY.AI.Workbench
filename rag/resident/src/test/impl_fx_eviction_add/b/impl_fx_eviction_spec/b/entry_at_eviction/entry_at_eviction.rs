use crate::a::addr::Addr;
use crate::a::arena_kind::ArenaKind;
use crate::a::d_type::DTypeD;
use crate::f::entry_address::EntryAddress;
use crate::a::generation::Generation;
use crate::b::map_error::MapError;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;

use crate::tests::impl_fx_eviction_add::b::impl_fx_eviction_spec::a::seg_len::SEG_LEN;

use crate::tests::impl_fx_eviction_add::b::impl_fx_eviction_spec::b::entry_at_eviction::a::slot_bytes_eviction::SLOT_BYTESEviction;
use crate::a::segment_id::SegmentId;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_states::SlotStates;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::IndexSegments;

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
