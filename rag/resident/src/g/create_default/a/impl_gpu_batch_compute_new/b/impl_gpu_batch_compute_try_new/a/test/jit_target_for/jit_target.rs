use crate::a::compute_capability::ComputeCapability;
use crate::b::reference_cc::REFERENCE_CC;
use crate::b::target_env_error::TargetEnvError;
use crate::g::create_default::a::impl_gpu_batch_compute_new::b::impl_gpu_batch_compute_try_new::a::jit_target_for::jit_target_for;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::string::ToString;

#[test]
fn jit_target() {
    assert_eq!(jit_target_for(REFERENCE_CC), Ok("sm_75".to_string()));
    assert_eq!(jit_target_for(ComputeCapability::new(12, 0)), Ok("sm_120".to_string()));
    let cc = ComputeCapability::new(6, 1);
    assert_eq!(jit_target_for(cc), Err(TargetEnvError::UnsupportedCapability(cc)));
}
