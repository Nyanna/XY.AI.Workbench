use crate::a::gpu_event_backend::GpuEventBackend;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::mock_event_gpu_measurer::MockEventGpuMeasurer;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;

impl GpuEventBackend for MockEventGpuMeasurer {
    fn query(&self) -> Result<bool, String> {
        Ok(true)
    }

    fn synchronize(&self) -> Result<(), String> {
        Ok(())
    }
}
