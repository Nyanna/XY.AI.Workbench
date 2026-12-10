use crate::a::addr::Addr;
use crate::b::entry_ref::EntryRef;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::eref_slot::erefSlot;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;
use std::option::Option::None;

#[test]
fn assignment_fixed_zero_slots() {
    let v = viewSlot(0, 0);
    let a = SlotAssignment::fixed(&v, Addr(0)).unwrap();
    assert_eq!(a.slot_count(), 0);
    assert_eq!(a.spanning_range(), None);
    assert!(a.bind(SlotKernel(0), erefSlot(1, 0)).is_err());
}
