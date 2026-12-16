use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::load_gpu_encoder::a::impl_gpu_subengine_load_model::tests::runs_real::RUNSReal;
use crate::r::gpu_handle_factory_with_scoring::a::build_gpu_handle::a::gpu_shared_for::gpu_shared_for::gpu_shared_for;
use std::clone::Clone;
use std::default::Default;
use std::env::temp_dir;
use std::sync::Arc;
use std::sync::atomic::Ordering;

/// Device manager over the real CUDA driver; fails loudly when no GPU is present.
pub(crate) fn real_gpu() -> (GpuShared, GpuDeviceManager) {
    let backend = Arc::new(CudaBackend::new());
    let devices = backend
        .devices()
        .unwrap_or_else(|e| panic!("CUDA driver is not available, the GPU tests need it: {e}"));
    assert!(!devices.is_empty(), "no CUDA device found, the GPU tests need device 0");
    let work_dir = temp_dir().join(format!(
        "xy_gpu_smoke_{}_{}",
        std::process::id(),
        RUNSReal.fetch_add(1, Ordering::SeqCst)
    ));
    let shared = gpu_shared_for(0, &work_dir).unwrap_or_else(|e| panic!("gpu shared: {e}"));
    let manager = GpuDeviceManager::new(
        backend as Arc<dyn GpuBackendBackend>,
        shared.clone(),
        GpuDeviceManagerConfig::default(),
    )
    .unwrap_or_else(|e| panic!("gpu device manager: {e:?}"));
    (shared, manager)
}
