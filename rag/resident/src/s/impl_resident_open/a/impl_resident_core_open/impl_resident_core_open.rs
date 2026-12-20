use crate::a::cpu_subengine_name::CPU_SUBENGINE_NAME;
use crate::a::device_selection::DeviceSelection;
use crate::a::device_selection::DeviceSelection::{CpuOnly, Dual, GpuOnly};
use crate::a::gpu_subengine_name::gpu_subengine_name;
use crate::a::index_id::IndexId;
use crate::a::model_id::ModelId;
use crate::a::pool_config::PoolConfig;
use crate::a::resident_error::ResidentError;
use crate::a::resident_error::ResidentError::{Device, Engine as ResidentErrorEngine};
use crate::a::resident_resolver::ResidentResolver;
use crate::b::device_counters::DeviceCounters;
use crate::b::engine_error::EngineError::Subengine;
use crate::b::normalization_params::NormalizationParams;
use crate::b::resident_config::ResidentConfig;
use crate::b::resident_task_error::ResidentTaskError;
use crate::c::model_descriptor::ModelDescriptor;
use crate::c::resident_engine_error::resident_engine_error;
use crate::c::resident_task::ResidentTask;
use crate::d::index::Index;
use crate::d::model_setup::ModelSetup;
use crate::e::model_registry::ModelRegistry;
use crate::e::resident_descriptor::resident_descriptor;
use crate::g::index_store::IndexStore;
use crate::h::queue_registrations::QueueRegistrations;
use crate::i::cpu_deps::CpuDeps;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::j::cpu_setup::CpuSetup;
use crate::j::gpu_setup::GpuSetup;
use crate::l::late_sink::LateSink;
use crate::m::resident_values::ResidentValues;
use crate::p::resident_core::resident_core::ResidentCore;
use crate::q::cpu_handle_factory_with_scoring::cpu_handle_factory_with_scoring::cpu_handle_factory_with_scoring;
use crate::r::gpu_handle_factory_with_scoring::gpu_handle_factory_with_scoring::gpu_handle_factory_with_scoring;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::gpu_ordinals::gpu_ordinals;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::index_names::index_names;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_batch_probe::resident_batch_probe;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_engine_builder::ResidentEngineBuilder;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_gpu_config::resident_gpu_config;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_plan_error::resident_plan_error;
use std::env::{temp_dir, var_os};
use std::path::PathBuf;
use std::process;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
impl ResidentCore {
    pub(crate) fn open(cfg: &ResidentConfig) -> Result<Self, ResidentError> {
        let descriptor = resident_descriptor(&cfg.model_dir)?;
        let mut indexes = Vec::new();
        for name in index_names(&cfg.index_dir, &cfg.indexes)? {
            indexes
                .push(Arc::new(IndexStore::open(&cfg.index_dir, &name, &descriptor)?));
        }
        Self::start(descriptor, cfg.devices, cfg.workers, indexes, None)
    }
    pub(crate) fn open_without_indexes(
        descriptor: ModelDescriptor,
        devices: DeviceSelection,
        workers: Option<usize>,
    ) -> Result<Self, ResidentError> {
        Self::start(descriptor, devices, workers, Vec::new(), None)
    }
    /// Opens a scoring-only session over the supplied view.
    pub(crate) fn open_index(
        descriptor: ModelDescriptor,
        devices: DeviceSelection,
        workers: Option<usize>,
        index: Arc<dyn Index>,
    ) -> Result<Self, ResidentError> {
        Self::start(descriptor, devices, workers, Vec::new(), Some(index))
    }
    fn start(
        descriptor: ModelDescriptor,
        devices: DeviceSelection,
        workers: Option<usize>,
        indexes: Vec<Arc<IndexStore>>,
        index: Option<Arc<dyn Index>>,
    ) -> Result<Self, ResidentError> {
        let gpus = match devices {
            CpuOnly => Vec::new(),
            GpuOnly | Dual => gpu_ordinals()?,
        };
        let scoring_only = index.is_some();
        let mut registered: Vec<Arc<dyn Index>> = indexes
            .iter()
            .map(|store| Arc::clone(store) as Arc<dyn Index>)
            .collect();
        if let Some(index) = index {
            registered.push(index);
        }
        let counters = Arc::new(DeviceCounters::new());
        let plans = WritePlanRegistry::new();
        let late = ResidentLateSink::new();
        let cpu_scores = devices != GpuOnly;
        let mut cpu = resident_cpu_setup(
            &descriptor,
            cpu_scores && !scoring_only,
            if cpu_scores { registered.clone() } else { Vec::new() },
            plans.clone(),
            Arc::clone(&counters),
        );
        if devices == Dual {
            cpu.token_budget = 1024;
        }
        let calibration_dir = calibration_root();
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
        for index in &registered {
            builder = builder.index(index.id(), Arc::clone(index));
        }
        builder = builder
            .handle_with(
                CPU_SUBENGINE_NAME,
                cpu_handle_factory_with_scoring(
                    cpu,
                    deps,
                    calibration_dir.join("cpu-cosine"),
                ),
            );
        for ordinal in gpus {
            let mut gpu = resident_gpu_setup(
                ordinal,
                &descriptor,
                registered.clone(),
                plans.clone(),
                Arc::clone(&counters),
            );
            gpu.encode = !scoring_only;
            gpu.require_complete = scoring_only;
            builder = builder
                .handle_with(
                    gpu_subengine_name(ordinal),
                    gpu_handle_factory_with_scoring(
                        gpu,
                        calibration_dir.join("gpu-dense"),
                    ),
                );
        }
        if let Some(workers) = workers {
            let workers = workers.max(1);
            builder = builder
                .workers(PoolConfig {
                    min_workers: workers,
                    max_workers: Some(workers),
                });
        } else if matches!(devices, CpuOnly | Dual) {
            builder = builder.workers(PoolConfig::for_cpu_work());
        }
        let engine = builder
            .start()
            .map_err(|error| match error {
                Subengine { name, reason } if name != CPU_SUBENGINE_NAME => {
                    Device(format!("{name}: {reason}"))
                }
                other => resident_engine_error(other),
            })?;
        if !late.bind(engine.sink()) {
            return Err(
                ResidentErrorEngine("the step sink was already bound".to_owned()),
            );
        }
        Ok(Self {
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
pub(crate) fn calibration_root() -> PathBuf {
    var_os("XDG_CACHE_HOME")
        .filter(|dir| !dir.is_empty())
        .map(PathBuf::from)
        .or_else(|| var_os("HOME").map(|dir| PathBuf::from(dir).join(".cache")))
        .unwrap_or_else(temp_dir)
        .join("xy-ai-resident")
}
pub(crate) fn resident_cpu_setup(
    descriptor: &ModelDescriptor,
    encode: bool,
    indexes: Vec<Arc<dyn Index>>,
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
pub(crate) fn resident_gpu_setup(
    ordinal: u32,
    descriptor: &ModelDescriptor,
    indexes: Vec<Arc<dyn Index>>,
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
        encode: true,
        encoder_dtypes: Vec::new(),
        segment_rows: 4096,
        indexes,
        require_complete: false,
        plans,
        counters,
        profiles: Vec::new(),
    }
}
