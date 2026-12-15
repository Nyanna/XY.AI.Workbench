use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::fixed_layout::FixedLayout;
use crate::a::slot_kernel::SlotKernel;
use std::option::Option::None;
use std::option::Option::Some;
use crate::d::addr_layout::AddrLayout::Fixed;

#[test]
fn fixed_lookup() {
    let l = Fixed(FixedLayout::new(100, 10, 3).unwrap());
    assert_eq!(l.len(), 3);
    assert_eq!(l.slot_of(Addr(99)), None);
    assert_eq!(l.slot_of(Addr(100)), Some(SlotKernel(0)));
    assert_eq!(l.slot_of(Addr(109)), Some(SlotKernel(0)));
    assert_eq!(l.slot_of(Addr(110)), Some(SlotKernel(1)));
    assert_eq!(l.slot_of(Addr(129)), Some(SlotKernel(2)));
    assert_eq!(l.slot_of(Addr(130)), None);
    assert_eq!(l.slot_range(SlotKernel(1)), Some(110..120));
    assert_eq!(l.slot_range(SlotKernel(3)), None);
}
