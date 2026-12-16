use crate::b::target_env_error::TargetEnvError::PathNotOffered;
use crate::b::target_env_error::TargetEnvError::UnsupportedCapability;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;
use crate::a::compute_capability::ComputeCapability;
use crate::b::min_acquire_cc::MIN_ACQUIRE_CC;
use crate::b::target_env_error::TargetEnvError;
use std::fmt;

impl Display for TargetEnvError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            UnsupportedCapability(cc) => write!(
                f,
                "unsupported compute capability {}.{}: minimum is {}.{}",
                cc.major, cc.minor, MIN_ACQUIRE_CC.major, MIN_ACQUIRE_CC.minor
            ),
            PathNotOffered(name) => {
                write!(f, "path not offered: {}", name)
            }
        }
    }
}
