use crate::a::bf16_compute::BF16_COMPUTE;
use crate::a::tensor_core_path::TENSOR_CORE_PATH;
use crate::b::target_env_error::TargetEnvError;
use crate::c::require_bf16_compute::require_bf16_compute;
use crate::c::require_tensor_core_path::require_tensor_core_path;
use std::result::Result::Err;

#[test]
fn paths_not_offered() {
    assert_eq!(require_tensor_core_path(), Err(TargetEnvError::PathNotOffered("tensor_core")));
    assert_eq!(require_bf16_compute(), Err(TargetEnvError::PathNotOffered("bf16_compute")));
    assert!(!TENSOR_CORE_PATH && !BF16_COMPUTE);
}
