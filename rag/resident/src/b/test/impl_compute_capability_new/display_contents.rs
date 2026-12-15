use crate::a::compute_capability::ComputeCapability;
use crate::b::target_env_error::TargetEnvError;
use std::string::ToString;
use crate::b::target_env_error::TargetEnvError::UnsupportedCapability;

#[test]
fn display_contents() {
    let s = UnsupportedCapability(ComputeCapability::new(6, 1)).to_string();
    assert!(s.contains("6.1"));
    assert!(TargetEnvError::PathNotOffered("tensor_core").to_string().contains("tensor_core"));
}
