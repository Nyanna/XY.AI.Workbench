use crate::a::compute_capability::ComputeCapability;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum TargetEnvError {
    /// Detected CC is below the minimum (7.0).
    UnsupportedCapability(ComputeCapability),
    /// A Tensor-Core or BF16-compute path was requested.
    PathNotOffered(&'static str),
}

#[cfg(test)]
#[path = "test/target_env_error.rs"]
mod tests;
