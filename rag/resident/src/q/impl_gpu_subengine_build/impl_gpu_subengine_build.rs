use crate::c::capability_set::CapabilitySet;
use crate::a::d_type_d::DTypeD;
use crate::d::detected_capabilities::DetectedCapabilities;
use crate::a::device_handle::DeviceHandle;
use crate::b::fp16_first_policy::Fp16FirstPolicy;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::f::gpu_error::GpuError;
use crate::g::gpu_lane_factory::GpuLaneFactory;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::a::index_id::IndexId;
use crate::o::index_memory::IndexMemory;
use crate::h::index_shared::IndexShared;
use crate::e::kernel_provider::KernelProvider;
use crate::g::kernel_register::KernelRegister;
use crate::b::lane_config::LaneConfig;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::a::model_id::ModelId;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::j::vram_manager::VramManager;
use crate::q::impl_gpu_subengine_build::a::default_kernel_names::default_kernel_names;
use crate::d::lane_config_fn::lane_config;
use crate::f::gpu_error::GpuError::Subengine as GpuErrorSubengine;
use crate::a::lane_kind::LaneKind::CopyD2H;
use crate::a::lane_kind::LaneKind::CopyH2D;
use crate::a::lane_kind::LaneKind::Insert;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::lane_kind::LaneKind::Update;
use std::clone::Clone;
use std::collections::HashMap;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::None;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;
use std::sync::Mutex;

impl GpuSubengine {
    pub(crate) fn build(
        info: GpuDeviceInfo,
        backend: Arc<dyn GpuBackendBackend>,
        shared: GpuShared,
        cfg: GpuConfig,
        detected: DetectedCapabilities,
    ) -> Result<Arc<GpuSubengine>, GpuError> {
        let ordinal = info.ordinal;
        let device = DeviceHandle::Gpu(ordinal);
        let lanes = [
            Query,
            Insert,
            Update,
            CopyH2D,
            CopyD2H,
        ]
            .into_iter()
            .map(|kind| lane_config(kind, device, cfg.lane_workspace_bytes))
            .collect();
        let core = SubengineCore::new(
                SubengineConfig {
                    name: format!("gpu:{ordinal}"),
                    device,
                    own_queue: QueueKind::Gpu,
                    own_capabilities: detected.capabilities.clone(),
                    shared_capabilities: detected.capabilities.clone(),
                    offers: vec![
                        ResourceKind::Encoder, ResourceKind::Scorer, ResourceKind::Index
                    ],
                    lanes,
                },
                Arc::new(GpuLaneFactory::new(Arc::clone(&backend), ordinal)),
                Arc::new(
                    Fp16FirstPolicy::new(cfg.default_dtype, default_kernel_names()),
                ),
                Arc::clone(&shared.kernels) as Arc<dyn KernelProvider>,
                Arc::clone(&shared.registrations),
            )
            .map_err(GpuErrorSubengine)?;
        core.adopt_scorer();
        let offers = Subengine::offers(&core);
        let vram = VramManager::new(ordinal, Arc::clone(&backend), &cfg);
        Ok(
            Arc::new(GpuSubengine {
                lanes: GpuLaneFactory::new(Arc::clone(&backend), ordinal),
                encoders: ResourceRegistry::new(cfg.lifecycle.clone()),
                info,
                backend,
                cfg,
                detected,
                shared,
                core: Arc::new(core),
                vram,
                offers,
                models: Mutex::new(HashMap::new()),
                segments: Mutex::new(None),
                indexes: Mutex::new(HashMap::new()),
            }),
        )
    }
}
