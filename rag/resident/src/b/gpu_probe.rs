use crate::a::compute_capability::ComputeCapability;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;
use std::string::String;

/// Supplied by the GPU binding; bound to one device context.
pub(crate) trait GpuProbe: Send + Sync {
    /// `None` if the device context is not available.
    fn compute_capability(&self) -> Option<ComputeCapability>;
    /// Marketing or chip name; `None` if unknown.
    fn device_name(&self) -> Option<String>;
}
