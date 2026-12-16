use crate::b::target_env_error::TargetEnvError::UnsupportedCapability;
use crate::a::compute_capability::ComputeCapability;
use crate::b::min_acquire_cc::MIN_ACQUIRE_CC;
use crate::b::target_env_error::TargetEnvError;
use std::cmp::PartialOrd;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

/// Validates a detected CC and returns the JIT arch string for it.
pub(crate) fn jit_target_for(detected: ComputeCapability) -> Result<String, TargetEnvError> {
    if detected < MIN_ACQUIRE_CC {
        Err(UnsupportedCapability(detected))
    } else {
        Ok(detected.jit_arch())
    }
}

#[cfg(test)]
#[path = "test/jit_target_for.rs"]
mod tests;
