use crate::a::precision::Precision;
use std::option::Option::None;

#[test]
fn values_outside_the_scale_are_rejected() {
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.1, 1.1] {
        assert_eq!(Precision::from_fraction(bad), None, "{bad}");
    }
}
