use crate::c::capability_set::CapabilitySet;
use crate::a::name::Name;
use crate::j::impl_subengine_core_new::a::gpu_reference::tests::n_::n;

#[test]
fn add_and_query() {
    let mut s = CapabilitySet::new();
    assert!(s.is_empty());
    assert!(s.add("a", "1"));
    assert!(!s.add("a", "1"));
    assert!(s.contains(&n("a"), &n("1")));
    assert!(!s.contains(&n("b"), &n("1")));
    assert!(s.values(&n("b")).is_none());
    assert!(!s.is_empty());
}
