use crate::a::addr::Addr;
use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::extent::Extent;
use crate::a::slot_kernel::SlotKernel;
use crate::c::variable_layout::VariableLayout;
use std::option::Option::None;
use std::option::Option::Some;
use crate::d::addr_layout::AddrLayout::Variable;

#[test]
fn extents_lookup_in_input_order() {
    let v = VariableLayout::from_extents(
            &[
                Extent { start: 50, len: 10 },
                Extent { start: 0, len: 5 },
                Extent { start: 5, len: 0 },
                Extent { start: 5, len: 20 },
            ],
        )
        .unwrap();
    assert!(v.offsets().is_none());
    let l = Variable(v);
    assert_eq!(l.len(), 4);
    assert_eq!(l.slot_of(Addr(0)), Some(SlotKernel(1)));
    assert_eq!(l.slot_of(Addr(5)), Some(SlotKernel(3)));
    assert_eq!(l.slot_of(Addr(24)), Some(SlotKernel(3)));
    assert_eq!(l.slot_of(Addr(25)), None);
    assert_eq!(l.slot_of(Addr(55)), Some(SlotKernel(0)));
    assert_eq!(l.slot_of(Addr(60)), None);
    assert_eq!(l.slot_range(SlotKernel(0)), Some(50..60));
    assert_eq!(l.slot_range(SlotKernel(2)), Some(5..5));
}
