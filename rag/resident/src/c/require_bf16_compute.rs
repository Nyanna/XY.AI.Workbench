use crate::b::target_env_error::TargetEnvError;
use std::result::Result::Err;
use std::result::Result;

pub(crate) fn require_bf16_compute() -> Result<(), TargetEnvError> {
    Err(TargetEnvError::PathNotOffered("bf16_compute"))
}
