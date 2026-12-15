use crate::b::arena_capacities::ArenaCapacities;
use crate::a::arena_kind::ArenaKind;
use crate::e::cuda_backend::CudaBackend;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::gpu_error::GpuError;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::e::init_request::InitRequest;
use crate::d::load_ticket::LoadTicket;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::mib_const::MIB;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::runs_gpu::RUNSGpu;
use crate::f::subengine::Subengine;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::a::gpu_shared_for::gpu_shared_for::gpu_shared_for;
use std::default::Default;
use std::option::Option::None;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;
use crate::a::arena_kind::ArenaKind::IndexSegments;
use crate::a::arena_kind::ArenaKind::MappedHost;
use crate::a::arena_kind::ArenaKind::ParameterBlock;
use crate::a::arena_kind::ArenaKind::Staging;
use crate::a::arena_kind::ArenaKind::Weights;
use crate::a::arena_kind::ArenaKind::Workspace;
use crate::e::init_request::InitRequest::Started;
use std::env::temp_dir;

/// Sub-engine of GPU 0 with reserved arenas (index segments and workspace included) and the e5
/// model registered and, if `load`, loaded; keep the manager alive as long as the sub-engine.
pub(crate) fn gpu_arena_subengine(load: bool) -> (GpuDeviceManager, Arc<GpuSubengine>) {
    let backend = Arc::new(CudaBackend::new());
    let devices = backend
        .devices()
        .unwrap_or_else(|e| panic!("CUDA driver is not available, the GPU tests need it: {e}"));
    assert!(!devices.is_empty(), "no CUDA device found, the GPU tests need device 0");
    let work_dir = temp_dir().join(format!(
        "xy_gpu_arena_{}_{}",
        std::process::id(),
        RUNSGpu.fetch_add(1, Ordering::SeqCst)
    ));
    let shared = gpu_shared_for(0, &work_dir).unwrap_or_else(|e| panic!("gpu shared: {e}"));
    let mut gpu = GpuConfig::default();
    gpu.arenas.set(Weights, MIB);
    gpu.arenas.set(IndexSegments, 8 * MIB);
    gpu.arenas.set(Workspace, 8 * MIB);
    gpu.arenas.set(Staging, MIB);
    gpu.arenas.set(ParameterBlock, 64 * 1024);
    gpu.arenas.set(MappedHost, 64 * 1024);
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
            Started(ticket) => sub.load_model(&e5_model(), ticket, Instant::now()).unwrap(),
            _ => panic!("the first request starts the load"),
        }
    }
    (manager, sub)
}
