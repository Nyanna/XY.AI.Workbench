use crate::a::compute_capability::ComputeCapability;

#[test]
fn acquire_support() {
    assert!(ComputeCapability::new(7, 0).supports_acquire_loads());
    assert!(ComputeCapability::new(7, 5).supports_acquire_loads());
    assert!(ComputeCapability::new(8, 0).supports_acquire_loads());
    assert!(!ComputeCapability::new(6, 1).supports_acquire_loads());
}
