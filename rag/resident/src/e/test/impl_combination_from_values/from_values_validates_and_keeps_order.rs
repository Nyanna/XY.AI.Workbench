use crate::b::axis_capability::AxisCapability;
use crate::c::combination::Combination;
use crate::c::combination_error::CombinationError;
use crate::a::name::Name;
use crate::b::value_capability::ValueCapability;
use std::clone::Clone;
use std::collections::BTreeMap;
use std::result::Result::Err;

#[test]
fn from_values_validates_and_keeps_order() {
    let mut map = BTreeMap::new();
    map.insert(AxisCapability::new("b"), ValueCapability::new("1"));
    map.insert(AxisCapability::new("a"), ValueCapability::new("2"));
    let c = Combination::from_values(map.clone()).unwrap();
    assert_eq!(c.values(), &map);
    assert!(c.seq_lens.is_empty());
    map.insert(AxisCapability::new("c"), ValueCapability::new("x,y"));
    assert!(matches!(Combination::from_values(map), Err(CombinationError::InvalidName(_))));
}
