use crate::d::addr_layout::AddrLayout;
use crate::a::addr_layout_error::AddrLayoutError;
use crate::a::fixed_layout::FixedLayout;
use crate::c::variable_layout::VariableLayout;
use crate::e::choose_layout::choose_layout;
use std::result::Result::Err;
use crate::d::addr_layout::AddrLayout::Fixed;

#[test]
fn choose_rules() {
    assert!(matches!(choose_layout(0, & [], 1000).unwrap(), AddrLayout::Variable(_)));
    assert!(
        matches!(choose_layout(0, & [0, 0], 1000).unwrap(), AddrLayout::Variable(_))
    );
    assert!(matches!(choose_layout(0, & [8, 8], 0).unwrap(), AddrLayout::Fixed(_)));
    assert!(matches!(choose_layout(0, & [8, 7], 0).unwrap(), AddrLayout::Variable(_)));
    assert!(matches!(choose_layout(0, & [8, 7], 63).unwrap(), AddrLayout::Fixed(_)));
    assert!(matches!(choose_layout(0, & [8, 7], 62).unwrap(), AddrLayout::Variable(_)));
    let big = u32::MAX as u64 + 1;
    assert!(
        matches!(choose_layout(0, & [big, big], 0).unwrap(), AddrLayout::Variable(_))
    );
    match choose_layout(5, &[8, 4], 500).unwrap() {
        Fixed(f) => assert_eq!(f.stride(), 8),
        _ => panic!("expected fixed"),
    }
    assert_eq!(choose_layout(u64::MAX, & [1, 2], 0), Err(AddrLayoutError::Overflow));
}
