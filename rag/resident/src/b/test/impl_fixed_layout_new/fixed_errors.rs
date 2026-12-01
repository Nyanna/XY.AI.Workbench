use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::fixed_layout::FixedLayout;
use std::result::Result::Err;

#[test]
fn fixed_errors() {
    assert_eq!(FixedLayout::new(0, 0, 3), Err(AddrLayoutError::ZeroStride));
    assert_eq!(FixedLayout::new(u64::MAX - 5, 4, 2), Err(AddrLayoutError::Overflow));
    assert!(FixedLayout::new(u64::MAX - 8, 4, 2).is_ok());
}
