use crate::a::compute_capability::ComputeCapability;
use crate::b::device_probe::DeviceProbe;
use crate::b::gpu_probe::GpuProbe;
use std::clone::Clone;
use std::option::Option;
use std::string::String;

impl GpuProbe for DeviceProbe {
    fn compute_capability(&self) -> Option<ComputeCapability> {
        self.capability
    }

    fn device_name(&self) -> Option<String> {
        self.name.clone()
    }
}
