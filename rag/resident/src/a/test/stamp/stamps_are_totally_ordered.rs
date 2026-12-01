use crate::a::stamp::Stamp;
use std::cmp::PartialOrd;
use std::default::Default;

#[test]
fn stamps_are_totally_ordered() {
    assert_eq!(Stamp(7), Stamp(7));
    assert!(Stamp(7) < Stamp(8));
    assert_eq!(Stamp::default(), Stamp(0));
}
