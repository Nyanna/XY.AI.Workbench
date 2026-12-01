use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::m::impl_inner_state_place::c::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;
use std::result::Result::Err;

#[test]
fn view_slot_range() {
    let v = viewSlot(3, 4096);
    assert_eq!(v.slot_range(SlotKernel(0)).unwrap(), 0..512);
    assert_eq!(v.slot_range(SlotKernel(2)).unwrap(), 1024..1536);
    assert_eq!(
        v.slot_range(SlotKernel(3)), Err(SlotError::SlotOutOfRange { slot : 3, count : 3 })
    );
}
