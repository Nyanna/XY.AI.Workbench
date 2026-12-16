use crate::a::compute_capability::ComputeCapability;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_on::fixture_on;
use crate::a::device_handle::DeviceHandle::Gpu;
use std::option::Option::Some;

pub(crate) fn fixtureGpu<const DIM: usize>() -> FixtureGpu<DIM> {
    fixture_on(Gpu(0), Some(ComputeCapability::new(7, 5)))
}
