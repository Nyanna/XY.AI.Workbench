use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_gpu::FixtureGpu;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::a::impl_kernel_register_new::tests::fixture_on::fixture_on;
use std::option::Option::Some;
use crate::a::device_handle::DeviceHandle::GpuHandle;

pub(crate) fn fixtureGpu<const DIM: usize>() -> FixtureGpu<DIM> {
    fixture_on(GpuHandle(0), Some(ComputeCapability::new(7, 5)))
}
