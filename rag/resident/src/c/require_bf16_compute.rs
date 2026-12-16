use crate::b::target_env_error::TargetEnvError::PathNotOffered;
use crate::b::target_env_error::TargetEnvError;
use std::result::Result::Err;
use std::result::Result;

pub(crate) fn require_bf16_compute() -> Result<(), TargetEnvError> {
    Err(PathNotOffered("bf16_compute"))
}
