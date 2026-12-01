use crate::a::compute_capability::ComputeCapability;

#[test]
fn jit_arch_strings() {
    assert_eq!(ComputeCapability::new(7, 5).jit_arch(), "sm_75");
    assert_eq!(ComputeCapability::new(8, 6).jit_arch(), "sm_86");
}
