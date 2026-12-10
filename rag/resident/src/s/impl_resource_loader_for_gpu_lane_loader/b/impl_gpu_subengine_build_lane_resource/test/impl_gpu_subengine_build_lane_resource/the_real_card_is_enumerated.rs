use crate::a::compute_capability::ComputeCapability;
use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::mib_fixture::MIBFixture;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real::real;
use std::ops::Index;

#[test]
fn the_real_card_is_enumerated() {
    let backend = real();
    let devices = backend.devices().unwrap();
    let card = &devices[0];
    assert_eq!(card.ordinal, 0);
    assert!(! card.name.is_empty());
    assert!(card.compute_capability.major >= 5, "{card:?}");
    assert!(card.multiprocessors > 0);
    assert!(card.total_memory > 1024 * MIBFixture);
}
