use crate::a::addr::Addr;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::b::region_handle::RegionHandle;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
#[cfg(test)]
use crate::m::impl_inner_state_place::c::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::region_slot::regionSlot;
use std::option::Option::Some;

#[test]
fn assignment_variable_errors() {
    let r = regionSlot(0, 100);
    assert_eq!(
        SlotAssignment::variable(r, Addr(0), & [60, 41]).err(),
        Some(SlotError::RegionTooSmall { needed : 101, available : 100 })
    );
    assert!(SlotAssignment::variable(r, Addr(0), & [60, 40]).is_ok());
    assert_eq!(
        SlotAssignment::variable(r, Addr(0), & [u64::MAX, 1]).err(),
        Some(SlotError::Addr(AddrLayoutError::Overflow))
    );
    let empty = SlotAssignment::variable(r, Addr(0), &[]).unwrap();
    assert_eq!(empty.slot_count(), 0);
}
