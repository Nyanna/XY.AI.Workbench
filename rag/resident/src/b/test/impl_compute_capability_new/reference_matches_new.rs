use crate::a::compute_capability::ComputeCapability;
use crate::b::reference_cc::REFERENCE_CC;

#[test]
fn reference_matches_new() {
    assert_eq!(ComputeCapability::new(7, 5), REFERENCE_CC);
}
