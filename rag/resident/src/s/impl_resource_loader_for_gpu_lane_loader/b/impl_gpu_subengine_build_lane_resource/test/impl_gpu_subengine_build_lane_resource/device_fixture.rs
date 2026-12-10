use crate::a::compute_capability::ComputeCapability;
use crate::b::gpu_device_info::GpuDeviceInfo;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;

pub(crate) fn deviceFixture(ordinal: u32) -> GpuDeviceInfo {
    GpuDeviceInfo {
        ordinal,
        name: format!("mock gpu {ordinal}"),
        compute_capability: ComputeCapability {
            major: 7,
            minor: 5,
        },
        multiprocessors: 22,
        total_memory: 6 * 1024 * MIBFixture,
    }
}
