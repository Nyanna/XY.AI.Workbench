use crate::b::target_env_error::TargetEnvError;
use std::result::Result::Err;
use std::result::Result;
use crate::b::target_env_error::TargetEnvError::PathNotOffered;

pub(crate) fn require_tensor_core_path() -> Result<(), TargetEnvError> {
    Err(PathNotOffered("tensor_core"))
}

#[cfg(test)]
#[path = "test/require_tensor_core_path.rs"]
mod tests;
