use crate::a::compute_capability::ComputeCapability;
use std::option::Option;
use std::string::String;

pub(crate) struct DeviceProbe {
    pub(crate) capability: Option<ComputeCapability>,
    pub(crate) name: Option<String>,
}
