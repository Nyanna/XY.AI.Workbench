use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::slot_kernel::SlotKernel;
use crate::c::variable_layout::VariableLayout;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn lengths_offsets_and_lookup() {
    let v = VariableLayout::from_lengths(10, &[4, 0, 0, 6, 0]).unwrap();
    assert_eq!(v.offsets().unwrap(), & [10, 14, 14, 14, 20, 20]);
    let l = AddrLayout::Variable(v);
    assert_eq!(l.len(), 5);
    assert_eq!(l.slot_of(Addr(9)), None);
    assert_eq!(l.slot_of(Addr(10)), Some(SlotKernel(0)));
    assert_eq!(l.slot_of(Addr(13)), Some(SlotKernel(0)));
    assert_eq!(l.slot_of(Addr(14)), Some(SlotKernel(3)));
    assert_eq!(l.slot_of(Addr(19)), Some(SlotKernel(3)));
    assert_eq!(l.slot_of(Addr(20)), None);
    assert_eq!(l.slot_range(SlotKernel(1)), Some(14..14));
    assert_eq!(l.slot_range(SlotKernel(5)), None);
}
