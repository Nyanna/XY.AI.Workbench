use crate::a::compute_capability::ComputeCapability;
use std::option::Option;

pub(crate) struct StubLoaderSubengine {
    pub(crate) capability: Option<ComputeCapability>,
}
