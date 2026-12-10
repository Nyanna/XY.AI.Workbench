use crate::e::cuda_backend::CudaBackend;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::p::gpu_subengine::GpuSubengine;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real_manager::real_manager;
use std::sync::Arc;

pub(crate) fn real_subengine() -> (Arc<CudaBackend>, Arc<GpuSubengine>) {
    let (backend, manager) = real_manager();
    let sub = manager.subengine(0).expect("device 0 is usable");
    (backend, sub)
}
