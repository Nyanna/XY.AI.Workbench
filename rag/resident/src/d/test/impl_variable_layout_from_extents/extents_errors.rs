use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::extent::Extent;
use crate::c::variable_layout::VariableLayout;
use std::result::Result::Err;

#[test]
fn extents_errors() {
    assert_eq!(
        VariableLayout::from_extents(& [Extent { start : 0, len : 10 }, Extent { start :
        9, len : 2 }]), Err(AddrLayoutError::Overlap)
    );
    assert_eq!(
        VariableLayout::from_extents(& [Extent { start : u64::MAX, len : 2 }]),
        Err(AddrLayoutError::Overflow)
    );
    assert!(
        VariableLayout::from_extents(& [Extent { start : 3, len : 0 }, Extent { start :
        0, len : 10 }]).is_ok()
    );
}
