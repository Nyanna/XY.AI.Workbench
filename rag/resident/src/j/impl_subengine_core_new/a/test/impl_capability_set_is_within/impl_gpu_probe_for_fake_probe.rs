use crate::a::compute_capability::ComputeCapability;
#[cfg(test)]
use crate::j::impl_subengine_core_new::a::impl_capability_set_is_within::tests::fake_probe::FakeProbe;
use crate::b::gpu_probe::GpuProbe;
use std::clone::Clone;
use std::option::Option;
use std::string::String;

impl GpuProbe for FakeProbe {
    fn compute_capability(&self) -> Option<ComputeCapability> {
        self.cc
    }

    fn device_name(&self) -> Option<String> {
        self.name.clone()
    }
}
