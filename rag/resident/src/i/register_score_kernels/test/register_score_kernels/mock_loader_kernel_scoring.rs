use crate::a::compute_capability::ComputeCapability;
use std::option::Option;

pub(crate) struct MockLoaderKernelScoring {
    pub(crate) cc: Option<ComputeCapability>,
}
