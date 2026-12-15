use crate::a::addr::Addr;
use crate::a::arena_kind::ArenaKind;
use crate::a::d_type::DType;
use crate::f::entry_address::EntryAddress;
use crate::a::generation::Generation;
use crate::b::map_error::MapError;
use crate::b::region_error::RegionError;
use crate::b::region_handle::RegionHandle;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::slot_bytes_update::SLOT_BYTESUpdate;
use crate::a::segment_id::SegmentId;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::a::slot_states::SlotStates;
use std::convert::From;
use std::sync::Arc;
use crate::a::arena_kind::ArenaKind::IndexSegments;

pub(crate) fn segmentUpdate(id: u64, offset: u64, slots: u32) -> EntryAddress {
    let region = RegionHandle::new(
        IndexSegments,
        offset,
        u64::from(slots) * SLOT_BYTESUpdate,
        Generation(1),
        )
        .unwrap();
    let view = SegmentView::new(
            region,
            slots,
            SlotClass::C32,
            4,
            DType::F32,
            Generation(1),
        )
        .unwrap();
    let states = Arc::new(SlotStates::new(&view));
    let assignment = Arc::new(SlotAssignment::fixed(&view, Addr(offset)).unwrap());
    EntryAddress::new(SegmentId(id), view, Addr(offset), states, assignment).unwrap()
}
