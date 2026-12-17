use crate::a::precision::Precision;
use std::option::Option::Some;

#[test]
fn fractions_round_to_the_nearest_level() {
    assert_eq!(Precision::from_fraction(0.0), Some(Precision::FASTEST));
    assert_eq!(Precision::from_fraction(1.0), Some(Precision::MOST_PRECISE));
    assert_eq!(Precision::from_fraction(0.5), Some(Precision::new(128)));
    assert_eq!(Precision::from_fraction(1.0 / 3.0), Some(Precision::new(85)));
    assert_eq!(Precision::from_fraction(0.001), Some(Precision::FASTEST));
}
