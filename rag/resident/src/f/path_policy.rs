use crate::c::capability_set::CapabilitySet;
use crate::b::compute_path::ComputePath;
use crate::a::device_handle::DeviceHandle;
use crate::e::resource_requirements::ResourceRequirements;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

/// Hardware-specific choice of the compute path. The sub-engine alone decides.
pub(crate) trait PathPolicy: Send + Sync {
    /// `None`: no path for these requirements on this hardware.
    fn select(
        &self,
        req: &ResourceRequirements,
        caps: &CapabilitySet,
        device: DeviceHandle,
    ) -> Option<ComputePath>;
}
