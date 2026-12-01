use crate::a::compute_capability::ComputeCapability;
use std::option::Option;

pub(crate) struct MockLoaderGpu {
    pub(crate) cc: Option<ComputeCapability>,
}
