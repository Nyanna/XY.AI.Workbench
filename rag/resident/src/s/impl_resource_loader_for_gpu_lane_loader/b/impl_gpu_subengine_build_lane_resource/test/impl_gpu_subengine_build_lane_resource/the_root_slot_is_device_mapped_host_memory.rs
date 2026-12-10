use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::a::root_slot::RootSlot;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::retained::retained;

#[test]
fn the_root_slot_is_device_mapped_host_memory() {
    let (backend, _) = retained();
    let first = backend.root_slot(0);
    let second = backend.root_slot(0);
    first.store_release(0xDEAD_BEEF);
    assert_eq!(second.load_acquire(), 0xDEAD_BEEF);
    assert_ne!(backend.root_device_address(0).unwrap(), 0);
    assert!(backend.root_device_address(5).is_none());
}
