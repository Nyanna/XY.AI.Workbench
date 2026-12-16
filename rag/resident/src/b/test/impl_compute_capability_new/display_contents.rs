use crate::a::compute_capability::ComputeCapability;
use crate::b::target_env_error::TargetEnvError;
use crate::b::target_env_error::TargetEnvError::UnsupportedCapability;
use std::string::ToString;

#[test]
fn display_contents() {
    let s = UnsupportedCapability(ComputeCapability::new(6, 1)).to_string();
    assert!(s.contains("6.1"));
    assert!(TargetEnvError::PathNotOffered("tensor_core").to_string().contains("tensor_core"));
}
