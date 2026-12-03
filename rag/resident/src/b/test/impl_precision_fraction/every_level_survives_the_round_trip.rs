use crate::a::precision::Precision;
use std::option::Option::Some;

#[test]
fn every_level_survives_the_round_trip() {
    assert_eq!(Precision::FASTEST.fraction(), 0.0);
    assert_eq!(Precision::MOST_PRECISE.fraction(), 1.0);
    for level in 0..=u8::MAX {
        let precision = Precision::new(level);
        assert_eq!(Precision::from_fraction(precision.fraction()), Some(precision));
    }
}
