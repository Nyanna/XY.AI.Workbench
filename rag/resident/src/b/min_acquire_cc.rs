use crate::a::compute_capability::ComputeCapability;

/// First CC with acquire-semantics loads.
pub(crate) const MIN_ACQUIRE_CC: ComputeCapability = ComputeCapability { major: 7, minor: 0 };
