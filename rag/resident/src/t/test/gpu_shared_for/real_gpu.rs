use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::i::gpu_shared::GpuShared;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::t::gpu_shared_for::gpu_shared_for;
use std::default::Default;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;

static RUNS: AtomicU64 = AtomicU64::new(0);

/// Device manager over the real CUDA driver; fails loudly when no GPU is present.
pub(crate) fn real_gpu() -> (GpuShared, GpuDeviceManager) {
    let backend = Arc::new(CudaBackend::new());
    let devices = backend
        .devices()
        .unwrap_or_else(|e| panic!("CUDA driver is not available, the GPU tests need it: {e}"));
    assert!(!devices.is_empty(), "no CUDA device found, the GPU tests need device 0");
    let work_dir = std::env::temp_dir().join(format!(
        "xy_gpu_smoke_{}_{}",
        std::process::id(),
        RUNS.fetch_add(1, Ordering::SeqCst)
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
