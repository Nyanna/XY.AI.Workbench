use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::c::variable_layout::VariableLayout;
use std::result::Result::Err;

#[test]
fn lengths_empty_and_overflow() {
    let v = VariableLayout::from_lengths(7, &[]).unwrap();
    assert_eq!(v.offsets().unwrap(), & [7]);
    assert!(AddrLayout::Variable(v).is_empty());
    assert_eq!(
        VariableLayout::from_lengths(u64::MAX, & [1]), Err(AddrLayoutError::Overflow)
    );
    assert_eq!(
        VariableLayout::from_lengths(0, & [u64::MAX, 1]), Err(AddrLayoutError::Overflow)
    );
}
