use crate::a::mask_value::MASK_VALUE;

#[test]
fn mask_value() {
    assert_eq!(MASK_VALUE, -10000.0);
    assert!(MASK_VALUE.is_finite() && MASK_VALUE.abs() < 65504.0);
}
