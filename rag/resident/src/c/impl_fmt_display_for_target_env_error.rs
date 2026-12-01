use crate::a::compute_capability::ComputeCapability;
use crate::b::min_acquire_cc::MIN_ACQUIRE_CC;
use crate::b::target_env_error::TargetEnvError;
use std::fmt;

impl fmt::Display for TargetEnvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TargetEnvError::UnsupportedCapability(cc) => write!(
                f,
                "unsupported compute capability {}.{}: minimum is {}.{}",
                cc.major, cc.minor, MIN_ACQUIRE_CC.major, MIN_ACQUIRE_CC.minor
            ),
            TargetEnvError::PathNotOffered(name) => {
                write!(f, "path not offered: {}", name)
            }
        }
    }
}
