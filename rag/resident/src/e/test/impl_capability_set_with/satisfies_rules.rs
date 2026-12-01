use crate::c::capability_set::CapabilitySet;

#[test]
fn satisfies_rules() {
    let s = CapabilitySet::new().with("a", "1").with("a", "2");
    assert!(s.satisfies(&CapabilitySet::new()));
    assert!(CapabilitySet::new().satisfies(&CapabilitySet::new()));
    assert!(s.satisfies(&CapabilitySet::new().with("a", "1")));
    assert!(!s.satisfies(&CapabilitySet::new().with("a", "3")));
    assert!(!s.satisfies(&CapabilitySet::new().with("b", "1")));
}
