use crate::a::addr::Addr;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::segment_view::SegmentView;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
#[cfg(test)]
use crate::m::impl_inner_state_place::c::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;
use std::option::Option::Some;

#[test]
fn assignment_fixed_overflow() {
    let v = viewSlot(2, 1024);
    assert_eq!(
        SlotAssignment::fixed(& v, Addr(u64::MAX - 10)).err(),
        Some(SlotError::Addr(AddrLayoutError::Overflow))
    );
}
