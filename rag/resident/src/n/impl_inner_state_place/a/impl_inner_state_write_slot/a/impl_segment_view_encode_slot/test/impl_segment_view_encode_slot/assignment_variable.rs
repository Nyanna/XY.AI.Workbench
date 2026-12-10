use crate::a::addr::Addr;
use crate::b::entry_ref::EntryRef;
use crate::b::region_handle::RegionHandle;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::eref_slot::erefSlot;
#[cfg(test)]
use crate::n::impl_inner_state_place::a::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::region_slot::regionSlot;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn assignment_variable() {
    let r = regionSlot(1000, 100);
    let a = SlotAssignment::variable(r, Addr(50_000), &[10, 0, 30]).unwrap();
    assert_eq!(a.slot_count(), 3);
    assert_eq!(a.device_addr(SlotKernel(2)).unwrap(), Addr(50_010));
    assert_eq!(a.byte_range(SlotKernel(0)).unwrap(), 1000..1010);
    assert_eq!(a.byte_range(SlotKernel(1)).unwrap(), 1010..1010);
    assert_eq!(a.byte_range(SlotKernel(2)).unwrap(), 1010..1040);
    a.bind(SlotKernel(2), erefSlot(5, 2)).unwrap();
    a.bind(SlotKernel(0), erefSlot(6, 0)).unwrap();
    assert_eq!(a.spanning_range(), Some(1000..1040));
    assert_eq!(
        a.byte_range(SlotKernel(3)), Err(SlotError::SlotOutOfRange { slot : 3, count : 3 })
    );
}
