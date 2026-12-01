use crate::a::compute_capability::ComputeCapability;
use std::option::Option;

pub(crate) struct MockProbe {
    pub(crate) capability: Option<ComputeCapability>,
}
