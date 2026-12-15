use crate::a::addr::Addr;
use crate::b::entry_ref::EntryRef;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_slot::erefSlot;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::view_slot::viewSlot;
use std::option::Option::None;

#[test]
fn assignment_fixed_zero_slots() {
    let v = viewSlot(0, 0);
    let a = SlotAssignment::fixed(&v, Addr(0)).unwrap();
    assert_eq!(a.slot_count(), 0);
    assert_eq!(a.spanning_range(), None);
    assert!(a.bind(SlotKernel(0), erefSlot(1, 0)).is_err());
}
