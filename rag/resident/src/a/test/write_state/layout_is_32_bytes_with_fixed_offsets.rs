use crate::a::state_size::STATE_SIZE;
use crate::a::warp_size::WARP_SIZE;
use crate::a::write_state::WriteState;
use std::mem::align_of;
use std::mem::offset_of;
use std::mem::size_of;

#[test]
fn layout_is_32_bytes_with_fixed_offsets() {
    assert_eq!(size_of::< WriteState > (), STATE_SIZE);
    assert_eq!(align_of::< WriteState > (), 8);
    assert_eq!(offset_of!(WriteState, ptr), 0);
    assert_eq!(offset_of!(WriteState, overflow_min), 8);
    assert_eq!(offset_of!(WriteState, capacity), 16);
    assert_eq!(offset_of!(WriteState, overflow_flag), 24);
    assert_eq!(offset_of!(WriteState, logged), 28);
    assert_eq!(WARP_SIZE, 32);
}
