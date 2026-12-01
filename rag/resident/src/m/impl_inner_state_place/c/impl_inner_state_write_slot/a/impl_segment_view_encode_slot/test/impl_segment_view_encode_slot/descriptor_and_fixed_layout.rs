use crate::a::addr::Addr;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::b::descriptor::Descriptor;
use crate::a::fixed_layout::FixedLayout;
use crate::c::segment_view::SegmentView;
use crate::c::slot_error::SlotError;
#[cfg(test)]
use crate::m::impl_inner_state_place::c::impl_inner_state_write_slot::a::impl_segment_view_encode_slot::impl_segment_view_encode_slot::tests::view_slot::viewSlot;
use std::result::Result::Err;

#[test]
fn descriptor_and_fixed_layout() {
    let v = viewSlot(3, 4096);
    let d = v.descriptor(Addr(1000)).unwrap();
    assert_eq!(d, Descriptor { start : Addr(1000), slot_count : 3, stride : 512 });
    assert_eq!(d.to_fixed_layout().unwrap(), FixedLayout::new(1000, 512, 3).unwrap());
    assert_eq!(
        v.descriptor(Addr(u64::MAX - 100)),
        Err(SlotError::Addr(AddrLayoutError::Overflow))
    );
    assert!(v.descriptor(Addr(u64::MAX - 1536)).is_ok());
}
