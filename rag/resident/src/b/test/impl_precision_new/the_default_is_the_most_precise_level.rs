use crate::a::precision::Precision;
use std::cmp::PartialOrd;
use std::default::Default;

#[test]
fn the_default_is_the_most_precise_level() {
    assert_eq!(Precision::default(), Precision::MOST_PRECISE);
    assert_eq!(Precision::default().level(), u8::MAX);
    assert_eq!(Precision::FASTEST, Precision::new(0));
    assert!(Precision::FASTEST < Precision::MOST_PRECISE);
}
