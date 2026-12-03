use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::e::gpu_config::GpuConfig;
use crate::e::init_request::InitRequest;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::subengine::Subengine;
use crate::p::gpu_subengine::GpuSubengine;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::t::gpu_shared_for::gpu_shared_for;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::e5_model::e5_model;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::time::Instant;

const MIB: u64 = 1024 * 1024;

static RUNS: AtomicU64 = AtomicU64::new(0);

/// Sub-engine of GPU 0 with reserved arenas (index segments and workspace included) and the e5
/// model registered and, if `load`, loaded; keep the manager alive as long as the sub-engine.
pub(crate) fn gpu_arena_subengine(load: bool) -> (GpuDeviceManager, Arc<GpuSubengine>) {
    let backend = Arc::new(CudaBackend::new());
    let devices = backend
        .devices()
        .unwrap_or_else(|e| panic!("CUDA driver is not available, the GPU tests need it: {e}"));
    assert!(!devices.is_empty(), "no CUDA device found, the GPU tests need device 0");
    let work_dir = std::env::temp_dir().join(format!(
        "xy_gpu_arena_{}_{}",
        std::process::id(),
        RUNS.fetch_add(1, Ordering::SeqCst)
    ));
    let shared = gpu_shared_for(0, &work_dir).unwrap_or_else(|e| panic!("gpu shared: {e}"));
    let mut gpu = GpuConfig::default();
    gpu.arenas.set(ArenaKind::Weights, MIB);
    gpu.arenas.set(ArenaKind::IndexSegments, 8 * MIB);
    gpu.arenas.set(ArenaKind::Workspace, 8 * MIB);
    gpu.arenas.set(ArenaKind::Staging, MIB);
    gpu.arenas.set(ArenaKind::ParameterBlock, 64 * 1024);
    gpu.arenas.set(ArenaKind::MappedHost, 64 * 1024);
    gpu.headroom = 0;
    let manager = GpuDeviceManager::new(
        backend as Arc<dyn GpuBackendBackend>,
        shared,
        GpuDeviceManagerConfig { devices: None, gpu },
    )
    .unwrap_or_else(|e| panic!("gpu device manager: {e:?}"));
    let sub = manager.subengine(0).expect("device 0 is usable");
    sub.activate().unwrap_or_else(|e| panic!("arena reservation: {e:?}"));
    sub.register_model(e5_model(), Arc::new(e5_descriptor())).unwrap();
    if load {
        match sub.request_model(&e5_model(), 1, Instant::now()).unwrap() {
            InitRequest::Started(ticket) => sub.load_model(&e5_model(), ticket, Instant::now()).unwrap(),
            _ => panic!("the first request starts the load"),
        }
    }
    (manager, sub)
}
