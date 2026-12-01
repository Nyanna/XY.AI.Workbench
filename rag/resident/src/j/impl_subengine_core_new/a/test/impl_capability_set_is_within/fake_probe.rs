use crate::a::compute_capability::ComputeCapability;
use std::option::Option;
use std::string::String;

pub(crate) struct FakeProbe {
    pub(crate) cc: Option<ComputeCapability>,
    pub(crate) name: Option<String>,
}
