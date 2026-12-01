use crate::a::compute_capability::ComputeCapability;
use crate::a::device_handle::DeviceHandle;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_gpu::FixtureGpu;
#[cfg(test)]
use crate::n::impl_gpu_manager_sync_to_vram::a::segment_entry::tests::fixture_on::fixture_on;
use std::option::Option::Some;

pub(crate) fn fixtureGpu<const DIM: usize>() -> FixtureGpu<DIM> {
    fixture_on(DeviceHandle::Gpu(0), Some(ComputeCapability::new(7, 5)))
}
