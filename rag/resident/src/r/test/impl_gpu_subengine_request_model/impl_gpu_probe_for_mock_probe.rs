use crate::a::compute_capability::ComputeCapability;
use crate::b::gpu_probe::GpuProbe;
#[cfg(test)]
use crate::r::impl_gpu_subengine_request_model::tests::mock_probe::MockProbe;
use std::option::Option::Some;
use std::option::Option;
use std::string::String;
use std::string::ToString;

impl GpuProbe for MockProbe {
    fn compute_capability(&self) -> Option<ComputeCapability> {
        self.capability
    }

    fn device_name(&self) -> Option<String> {
        Some("mock gpu".to_string())
    }
}
