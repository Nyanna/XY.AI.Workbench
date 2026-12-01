use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn order_independence() {
    let a = CapabilitySet::new().with("x", "2").with("x", "1").with("a", "z");
    let b = CapabilitySet::new().with("a", "z").with("x", "1").with("x", "2");
    assert_eq!(a, b);
    assert_eq!(serde_json::to_string(&a).unwrap(), serde_json::to_string(&b).unwrap());
    let pairs: Vec<_> = a.iter().map(|(x, y)| format!("{x}{y}")).collect();
    assert_eq!(pairs, ["az", "x1", "x2"]);
}
