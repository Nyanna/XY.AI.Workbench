use crate::a::compute_capability::ComputeCapability;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct GpuDeviceInfo {
    pub(crate) ordinal: u32,
    pub(crate) name: String,
    pub(crate) compute_capability: ComputeCapability,
    /// Streaming multiprocessors (compute units).
    pub(crate) multiprocessors: u32,
    pub(crate) total_memory: u64,
}
