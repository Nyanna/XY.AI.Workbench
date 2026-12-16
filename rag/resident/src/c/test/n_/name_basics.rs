use crate::a::name::Name;
use crate::tests::name_fixture::n;
use std::cmp::PartialOrd;
use std::convert::From;
use std::string::ToString;

#[test]
fn name_basics() {
    assert_eq!(Name::from_number(0).as_str(), "0");
    assert_eq!(Name::from(128u64), Name::from("128".to_string()));
    assert!(n("10") < n("9"));
    assert_eq!(n("").as_str(), "");
    assert_eq!(n("x").to_string(), "x");
}
