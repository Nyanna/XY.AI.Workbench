use crate::b::batch_info::BatchInfo;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_subengine_name::CPU_SUBENGINE_NAME;
use crate::g::chain_input::ChainInput;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_deps::CpuDeps;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::cpu_setup::CpuSetup;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type::DTypeD;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_selection::DeviceSelection;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::gpu_setup::GpuSetup;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::l::late_sink::LateSink;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::model_setup::ModelSetup;
use crate::b::normalization_params::NormalizationParams;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::a::pool_config::PoolConfig;
use crate::c::precision_profile::PrecisionProfile;
use crate::h::queue_registrations::QueueRegistrations;
use crate::b::resident_config::ResidentConfig;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_engine_builder::ResidentEngineBuilder;
use crate::a::resident_error::ResidentError;
use crate::a::resident_resolver::ResidentResolver;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::m::resident_values::ResidentValues;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::j::subengine_handle::SubengineHandle;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::gpu_subengine_name::gpu_subengine_name;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::index_names::index_names;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_batch_probe::resident_batch_probe;
use crate::e::resident_descriptor::resident_descriptor;
use crate::c::resident_engine_error::resident_engine_error;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_gpu_config::resident_gpu_config;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_plan_error::resident_plan_error;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::default::Default;
use std::env;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::process;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::ToString;
use std::sync::Arc;
use std::sync::atomic::AtomicU64;
use std::sync::atomic::Ordering;
use std::vec::Vec;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::cpu_handle_factory::cpu_handle_factory_with_scoring;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::gpu_handle_factory::gpu_handle_factory_with_scoring;
use crate::a::device_selection::DeviceSelection::CpuOnly;
use crate::a::device_selection::DeviceSelection::Dual;
use crate::a::device_selection::DeviceSelection::GpuOnly;
use crate::a::resident_error::ResidentError::Device;
use crate::b::engine_error::EngineError::Subengine;
use std::env::temp_dir;
use std::env::var_os;
use std::path::Path;
use std::path::PathBuf;
impl ResidentCore {
    /// Opens the indexes and starts the engine on the selected devices. A GPU selection without a
    /// usable GPU fails with `ResidentError::Device`; there is no fallback to the CPU.
    pub(crate) fn open(cfg: &ResidentConfig) -> Result<ResidentCore, ResidentError> {
        let descriptor = resident_descriptor(&cfg.model_dir)?;
        let gpus = match cfg.devices {
            CpuOnly => Vec::new(),
            GpuOnly | Dual => gpu_ordinals()?,
        };
        let mut indexes = Vec::new();
        for name in index_names(&cfg.index_dir, &cfg.indexes)? {
            indexes
                .push(Arc::new(IndexStore::open(&cfg.index_dir, &name, &descriptor)?));
        }
        let counters = Arc::new(DeviceCounters::new());
        let plans = WritePlanRegistry::new();
        let late = ResidentLateSink::new();
        let cpu_encodes = cfg.devices != GpuOnly;
        let mut cpu = resident_cpu_setup(
            &descriptor,
            cpu_encodes,
            if cpu_encodes { indexes.clone() } else { Vec::new() },
            plans.clone(),
            Arc::clone(&counters),
        );
        if cfg.devices == Dual {
            cpu.token_budget = 1024;
        }
        let cpu_scoring_cache = (cpu_encodes && !indexes.is_empty())
            .then(|| calibration_root(&cfg.index_dir).join("cpu-cosine"));
        let deps = CpuDeps {
            models: Arc::new(ModelRegistry::with_builtin()),
            registrations: Arc::new(QueueRegistrations::new()),
        };
        let mut builder = ResidentEngineBuilder::new()
            .model(descriptor.clone())
            .task_resolver(Arc::new(ResidentResolver::new()))
            .value_builder(
                Arc::new(ResidentValues {
                    late: late.clone(),
                    plans: plans.clone(),
                }),
            )
            .plan_error(resident_plan_error())
            .batch_probe(resident_batch_probe());
        for store in &indexes {
            builder = builder.index(store.id.clone(), store.index());
        }
        builder = builder
            .handle_with(
                CPU_SUBENGINE_NAME,
                cpu_handle_factory_with_scoring(cpu, deps, cpu_scoring_cache),
            );
        for ordinal in gpus {
            let gpu = resident_gpu_setup(
                ordinal,
                &descriptor,
                indexes.clone(),
                plans.clone(),
                Arc::clone(&counters),
            );
            let scoring_cache = (!indexes.is_empty())
                .then(|| calibration_root(&cfg.index_dir).join("gpu-dense"));
            builder = builder
                .handle_with(
                    gpu_subengine_name(ordinal),
                    gpu_handle_factory_with_scoring(gpu, scoring_cache),
                );
        }
        if let Some(workers) = cfg.workers {
            let workers = workers.max(1);
            builder = builder
                .workers(PoolConfig {
                    min_workers: workers,
                    max_workers: Some(workers),
                });
        } else if matches!(
            cfg.devices, DeviceSelection::CpuOnly | DeviceSelection::Dual
        ) {
            builder = builder.workers(PoolConfig::for_cpu_work());
        }
        let engine = builder
            .start()
            .map_err(|e| match e {
                Subengine { name, reason } if name != CPU_SUBENGINE_NAME => {
                    Device(format!("{name}: {reason}"))
                }
                other => resident_engine_error(other),
            })?;
        if !late.bind(engine.sink()) {
            return Err(
                ResidentError::Engine("the step sink was already bound".to_string()),
            );
        }
        Ok(ResidentCore {
            engine,
            indexes,
            counters,
            plans,
            model: ModelId(descriptor.model_id.clone()),
            dimension: descriptor.dimension,
        })
    }
}
pub(crate) static NEXT_WORK_DIR: AtomicU64 = AtomicU64::new(0);
pub(crate) type ResidentLateSink = LateSink<ResidentTask, ResidentTaskError>;
/// Ordinals of the CUDA devices; an error when the driver is missing or reports no device.
pub(crate) fn gpu_ordinals() -> Result<Vec<u32>, ResidentError> {
    let devices = CudaBackend::new()
        .devices()
        .map_err(|e| Device(format!("CUDA driver: {e}")))?;
    if devices.is_empty() {
        return Err(Device("no CUDA device found".to_string()));
    }
    Ok(devices.iter().map(|device| device.ordinal).collect())
}
/// CPU sub-engine setup of the resident engine; without `encode` the CPU only tokenizes, and
/// `indexes` are the indexes it writes and scores.
pub(crate) fn resident_cpu_setup(
    descriptor: &ModelDescriptor,
    encode: bool,
    indexes: Vec<Arc<IndexStore>>,
    plans: WritePlanRegistry,
    counters: Arc<DeviceCounters>,
) -> CpuSetup {
    CpuSetup {
        token_budget: 4096,
        tokenize_batch: 32,
        model: ModelId(descriptor.model_id.clone()),
        setup: ModelSetup {
            descriptor: Arc::new(descriptor.clone()),
            normalization: NormalizationParams::default(),
            external_normalizer: None,
        },
        encode,
        indexes,
        plans,
        counters,
    }
}
/// GPU sub-engine setup of device `ordinal` with 128 MiB of VRAM index segments (about 170k
/// half-precision rows of the e5-small dimension) and 32 MiB of workspace.
pub(crate) fn resident_gpu_setup(
    ordinal: u32,
    descriptor: &ModelDescriptor,
    indexes: Vec<Arc<IndexStore>>,
    plans: WritePlanRegistry,
    counters: Arc<DeviceCounters>,
) -> GpuSetup {
    let work_dir = temp_dir()
        .join(
            format!(
                "xy-resident-nvcc-{}-{ordinal}-{}", process::id(), NEXT_WORK_DIR
                .fetch_add(1, Ordering::Relaxed)
            ),
        );
    GpuSetup {
        ordinal,
        gpu: resident_gpu_config(128 << 20, 32 << 20),
        work_dir,
        token_budget: 4096,
        model: ModelId(descriptor.model_id.clone()),
        descriptor: Arc::new(descriptor.clone()),
        encoder_dtypes: Vec::new(),
        segment_rows: 4096,
        indexes,
        plans,
        counters,
        profiles: Vec::new(),
    }
}
fn calibration_root(index_dir: &Path) -> PathBuf {
    var_os("XDG_CACHE_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            var_os("HOME").map(|dir| PathBuf::from(dir).join(".cache"))
        })
        .unwrap_or_else(|| index_dir.to_path_buf())
        .join("xy-ai-resident")
}
