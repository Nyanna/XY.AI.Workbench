use crate::b::target_env_error::TargetEnvError;
use crate::b::target_env_error::TargetEnvError::PathNotOffered;
use std::result::Result::Err;
use std::result::Result;

pub(crate) fn require_tensor_core_path() -> Result<(), TargetEnvError> {
    Err(PathNotOffered("tensor_core"))
}

#[cfg(test)]
#[path = "test/require_tensor_core_path.rs"]
mod tests;
