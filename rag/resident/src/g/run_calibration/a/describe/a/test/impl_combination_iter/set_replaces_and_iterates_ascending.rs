use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::convert::Into;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn set_replaces_and_iterates_ascending() {
    let mut c = Combination::new();
    c.set("b", "1").unwrap();
    c.set("a", "2").unwrap();
    c.set("b", "3").unwrap();
    let pairs: Vec<(String, String)> = c
        .iter()
        .map(|(a, v)| (a.as_str().to_string(), v.as_str().to_string()))
        .collect();
    assert_eq!(pairs, vec![("a".into(), "2".into()), ("b".into(), "3".into())]);
    assert_eq!(c.value(&AxisCapability::new("b")), Some(&ValueCapability::new("3")));
    assert_eq!(c.value(&AxisCapability::new("z")), None);
}
