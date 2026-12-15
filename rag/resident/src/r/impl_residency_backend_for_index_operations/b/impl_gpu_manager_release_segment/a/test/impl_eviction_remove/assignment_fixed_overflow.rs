use crate::a::addr::Addr;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_slot::viewSlot;
use std::option::Option::Some;

#[test]
fn assignment_fixed_overflow() {
    let v = viewSlot(2, 1024);
    assert_eq!(
        SlotAssignment::fixed(& v, Addr(u64::MAX - 10)).err(),
        Some(SlotError::Addr(AddrLayoutError::Overflow))
    );
}
