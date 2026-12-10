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
use std::option::Option::Some;

#[test]
fn assignment_fixed_bind_lookup_unbind() {
    let v = viewSlot(4, 4 * 512);
    let a = SlotAssignment::fixed(&v, Addr(1 << 20)).unwrap();
    assert_eq!(a.slot_count(), 4);
    assert_eq!(a.spanning_range(), None);
    a.bind(SlotKernel(1), erefSlot(10, 0)).unwrap();
    a.bind(SlotKernel(3), erefSlot(10, 1)).unwrap();
    assert_eq!(a.lookup(SlotKernel(1)), Some(erefSlot(10, 0)));
    assert_eq!(a.lookup(SlotKernel(0)), None);
    assert_eq!(a.lookup(SlotKernel(99)), None);
    assert_eq!(a.slot_of_entry(erefSlot(10, 1)), Some(SlotKernel(3)));
    assert_eq!(a.slot_of_entry(erefSlot(11, 0)), None);
    assert_eq!(a.device_addr(SlotKernel(2)).unwrap(), Addr((1 << 20) + 1024));
    assert_eq!(a.byte_range(SlotKernel(1)).unwrap(), 4608..5120);
    assert_eq!(a.spanning_range(), Some(4608..6144));
    assert_eq!(a.unbind(SlotKernel(3)).unwrap(), Some(erefSlot(10, 1)));
    assert_eq!(a.unbind(SlotKernel(3)).unwrap(), None);
    assert_eq!(a.slot_of_entry(erefSlot(10, 1)), None);
    assert_eq!(a.spanning_range(), Some(4608..5120));
}
