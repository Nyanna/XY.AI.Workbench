use crate::d::background_pool::BackgroundPool;
use crate::c::capability_set::CapabilitySet;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_deps::CpuDeps;
use crate::c::cpu_error::CpuError;
use crate::d::cpu_kernel_register::CpuKernelRegister;
use crate::a::cpu_lane_factory::CpuLaneFactory;
use crate::i::cpu_manager::CpuManager;
use crate::a::cpu_path_policy::CpuPathPolicy;
use crate::j::cpu_subengine::CpuSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::a::cpu_subengine_config::CpuSubengineConfig;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::e::kernel_provider::KernelProvider;
use crate::b::lane_config::LaneConfig;
use crate::a::lane_kind::LaneKind;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::d::loaded_encoder::LoadedEncoder;
use crate::c::loaded_tokenizer::LoadedTokenizer;
use crate::e::model_entry::ModelEntry;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::a::name::Name;
use crate::a::pool_error::PoolError;
use crate::a::queue_kind::QueueKind;
use crate::h::queue_registrations::QueueRegistrations;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::f::subengine::Subengine;
use crate::d::subengine_config::SubengineConfig;
use crate::i::subengine_core::SubengineCore;
use crate::b::subengine_error::SubengineError;
use crate::a::logical_cores::logical_cores;
use crate::e::precision_capabilities::precision_capabilities::precision_capabilities;
use std::clone::Clone;
use std::cmp::Ord;
use std::collections::HashMap;
use std::iter::Extend;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::AtomicUsize;
use crate::a::lane_kind::LaneKind::CopyH2D;
use crate::a::lane_kind::LaneKind::Insert;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::lane_kind::LaneKind::Update;
use crate::c::cpu_error::CpuError::InvalidConfig;
use crate::c::cpu_error::CpuError::Pool;

impl CpuSubengine {
    /// Validates, builds the core, the registries and the calibration pool. Loads nothing.
    pub(crate) fn new(
        cfg: CpuSubengineConfig,
        deps: CpuDeps,
    ) -> Result<Arc<Self>, CpuError> {
        if cfg.name.is_empty() {
            return Err(InvalidConfig("name is empty".to_string()));
        }
        let mut own = precision_capabilities(DeviceKind::CpuKind);
        own.extend(cfg.extra_capabilities.iter().map(|(a, v)| (a.clone(), v.clone())));
        let shared = cfg.shared_capabilities.clone().unwrap_or_else(|| own.clone());
        let lanes = [
            Query,
            Insert,
            Update,
            CopyH2D,
        ]
            .into_iter()
            .map(|kind| LaneConfig::preset(kind, DeviceHandle::CpuHandle))
            .collect();
        let kernels = Arc::new(CpuKernelRegister::with_builtin());
        let core = SubengineCore::new(
                SubengineConfig {
                    name: cfg.name.clone(),
                    device: DeviceHandle::CpuHandle,
                    own_queue: QueueKind::Cpu,
                    own_capabilities: own.clone(),
                    shared_capabilities: shared,
                    offers: cfg.offers.clone(),
                    lanes,
                },
                Arc::new(CpuLaneFactory),
                Arc::new(CpuPathPolicy),
                Arc::clone(&kernels) as Arc<dyn KernelProvider>,
                Arc::clone(&deps.registrations),
            )
            .map_err(CpuError::Subengine)?;
        core.adopt_scorer();
        let calibration = BackgroundPool::new(
                &format!("{}-calib", cfg.name),
                cfg.calibration_threads.max(1),
            )
            .map_err(Pool)?;
        let offers = Subengine::offers(&core);
        Ok(
            Arc::new(Self {
                name: cfg.name,
                active_workers: Arc::new(AtomicUsize::new(0)),
                cores: logical_cores(),
                core: Arc::new(core),
                models: deps.models,
                own_capabilities: own,
                offers,
                ram_ttl: cfg.lifecycle.ram_ttl(),
                kernels,
                manager: CpuManager::new(),
                encoders: ResourceRegistry::new(cfg.lifecycle.clone()),
                tokenizers: ResourceRegistry::new(cfg.lifecycle),
                entries: Mutex::new(HashMap::new()),
                calibration,
            }),
        )
    }
}
