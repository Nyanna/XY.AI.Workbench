use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::b::impl_gpu_subengine_build_lane_resource::impl_gpu_subengine_build_lane_resource::tests::real::real;
use std::sync::Arc;

pub(crate) fn retained() -> (Arc<CudaBackend>, GpuDeviceInfo) {
    let backend = real();
    let info = backend.devices().unwrap().remove(0);
    backend.retain_primary_context(info.ordinal).unwrap();
    (backend, info)
}
