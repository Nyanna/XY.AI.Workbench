use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::batch_limit::BatchLimit::Tokens;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::lane_kind::LaneKind::Query;
use crate::a::memory_class::MemoryClass::Vram;
use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index as ResourceKindIndex;
use crate::a::resource_kind::ResourceKind::Scorer;
use cudarc::driver::result::device::get;
use cudarc::driver::result::device::get_uuid;
use cudarc::driver::sys::cuDriverGetVersion;
use std::thread::Builder;
use crate::a::abort_step::AbortStep;
use crate::a::batch_limit::BatchLimit;
use crate::f::batch_runner::BatchRunner;
use crate::c::calibration_config::CalibrationConfig;
use crate::e::calibration_record::CalibrationRecord;
use crate::e::calibration_request::CalibrationRequest;
use crate::c::capability_set::CapabilitySet;
use crate::a::compute_capability::ComputeCapability;
use crate::e::cuda_backend::CudaBackend;
use crate::a::d_type_d::DTypeD;
use crate::i::dense_measure::DenseMeasure;
use crate::a::device_class::DeviceClass;
use crate::b::device_counters::DeviceCounters;
use crate::a::device_handle::DeviceHandle;
use crate::a::device_kind::DeviceKind;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::i::feed_factory::FeedFactory;
use crate::h::feed_step::FeedStep;
use crate::a::fingerprint::Fingerprint;
use crate::f::finished_lane::FinishedLane;
use crate::g::finished_router::FinishedRouter;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::g::gpu_completion::GpuCompletion;
use crate::e::gpu_config::GpuConfig;
use crate::b::gpu_device_info::GpuDeviceInfo;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::q::gpu_encode_runner::GpuEncodeRunner;
use crate::f::gpu_error::GpuError;
use crate::p::gpu_index_write_runner::GpuIndexWriteRunner;
use crate::g::gpu_lane_factory::GpuLaneFactory;
use crate::q::gpu_lane_loader::GpuLaneLoader;
use crate::h::gpu_lane_resource::GpuLaneResource;
use crate::h::gpu_score_calibration::GpuScoreCalibration;
use crate::p::gpu_score_runner::GpuScoreRunner;
use crate::j::gpu_setup::GpuSetup;
use crate::i::gpu_shared::GpuShared;
use crate::p::gpu_subengine::GpuSubengine;
use crate::h::gpu_workspace::GpuWorkspace;
use crate::o::handle_factory::HandleFactory;
use crate::d::index::Index;
use crate::a::index_id::IndexId;
use crate::f::index_manager::IndexManager;
use crate::o::index_memory::IndexMemory;
use crate::b::index_spec::IndexSpec;
use crate::g::index_store::IndexStore;
use crate::e::init_starter::InitStarter;
use crate::b::inner_resource::InnerResource;
use crate::a::kernel_dense_dot::KERNEL_DENSE_DOT;
use crate::g::kernel_register::KernelRegister;
use crate::e::lane::Lane;
use crate::b::lane_config::LaneConfig;
use crate::f::lane_factory::LaneFactory;
use crate::a::lifecycle_config::LifecycleConfig;
use crate::b::lifecycle_error::LifecycleError;
use crate::d::load_ticket::LoadTicket;
use crate::g::measure_backend::MeasureBackend;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::c::notification_topology::NotificationTopology;
use crate::h::op_meta::OpMeta;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::e::pending_encode::PendingEncode;
use crate::b::persist_error::PersistError;
use crate::c::precision_profile::PrecisionProfile;
use crate::a::pull_filter::PullFilter;
use crate::d::queue::Queue;
use crate::a::queue_kind::QueueKind;
use crate::a::resource::RESOURCE;
use crate::a::rows_gpu::ROWSGpu;
use crate::m::resident_step::ResidentStep;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::c::resource_struct::Resource;
use crate::g::resource_calibration::ResourceCalibration;
use crate::a::resource_key::ResourceKey;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::resource_resolver::ResourceResolver;
use crate::f::resource_slot::ResourceSlot;
use crate::a::slot_class::SlotClass;
use crate::c::slot_error::SlotError;
use crate::n::step_closer::StepCloser;
use crate::f::step_output::StepOutput;
use crate::f::subengine::Subengine;
use crate::j::subengine_handle::SubengineHandle;
use crate::g::subengine_loop::SubengineLoop;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::a::task_id::TaskId;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::h::calibrate_record::calibrate_record::calibrate_record;
use crate::f::cpu_resource_key::cpu_resource_key;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::gpu_index_write_runner_for::gpu_index_write_runner_for;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_op_accepted::gpu_op_accepted;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_score_runner_for::gpu_score_runner_for::gpu_score_runner_for;
use crate::r::gpu_handle_factory_with_scoring::a::gpu_shared_for::gpu_shared_for::gpu_shared_for;
use crate::a::gpu_subengine_name::gpu_subengine_name;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_workspace_for::gpu_workspace_for;
use crate::d::lane_config_fn::lane_config;
use crate::d::model_revision::model_revision;
use crate::r::gpu_handle_factory_with_scoring::a::register_gpu_encoders::register_gpu_encoders::register_gpu_encoders;
use crate::d::supports_dense_profile::supports_dense_profile;
use cudarc::driver::result;
use cudarc::driver::sys::cudaError_enum as CUresult;
use log::warn;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::Ord;
use std::cmp::PartialEq;
use std::collections::HashMap;
use std::collections::HashSet;
use std::convert::Into;
use std::convert::TryFrom;
use std::default::Default;
use std::iter::Iterator;
use std::ops::Deref;
use std::ops::Fn;
use std::ops::FnMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::path::PathBuf;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use std::time::Instant;
use std::vec::Vec;

pub(crate) fn gpu_handle_factory_with_scoring(
    cfg: GpuSetup,
    scoring_cache: Option<PathBuf>,
) -> HandleFactory<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()> {
    Box::new(move |wiring| build_gpu_handle(cfg, wiring, scoring_cache))
}

pub(crate) const MAX_DEVIATIONGpu: f64 = 0.00001;

pub(crate) fn attach_gpu_index(
    sub: &GpuSubengine, store: &IndexStore, dimension: usize, segment_rows: u64,
) -> Result<(), String> {
    let fail = |reason: String| format!("index {}: {reason}", store.id);
    let index = store.index();
    let dtype = index.dtype();
    let manager = Arc::new(IndexManager::new(store.id.clone()));
    if !manager.attach(index) {
        return Err(fail("the index manager refused the index".into()));
    }
    let dim = u32::try_from(dimension).map_err(|_| fail(format!("dimension {dimension} is too large")))?;
    let class = SlotClass::custom(1).map_err(|e| fail(format!("{e:?}")))?;
    let row_bytes = dimension as u64 * dtype.size_in_bytes() as u64;
    let spec = IndexSpec { class, dim, dtype, segment_bytes: segment_rows.max(1) * row_bytes };
    sub.attach_index(store.id.clone(), manager, spec).map_err(|e| fail(format!("{e:?}")))?;
    Ok(())
}

pub(crate) fn build_gpu_handle(
    cfg: GpuSetup,
    wiring: &EngineWiring<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()>,
    scoring_cache: Option<PathBuf>,
) -> Result<SubengineHandle, String> {
    let name = gpu_subengine_name(cfg.ordinal);
    let backend = Arc::new(CudaBackend::new());
    let shared = gpu_shared_for(cfg.ordinal, &cfg.work_dir).map_err(|e| format!("{name}: {e}"))?;
    let devices = Arc::new(GpuDeviceManager::new(
        backend as Arc<dyn GpuBackendBackend>, shared,
        GpuDeviceManagerConfig { devices: Some(vec![cfg.ordinal]), gpu: cfg.gpu.clone() },
    ).map_err(|e| format!("{name}: {e:?}"))?);
    let sub = devices.subengine(cfg.ordinal).ok_or_else(|| format!("{name} is not usable"))?;
    sub.activate().map_err(|e| format!("{name}: arena reservation: {e}"))?;
    let encoders = register_gpu_encoders(&sub, &cfg.model, &cfg.descriptor, &cfg.encoder_dtypes)?;
    let dimension = cfg.descriptor.dimension;
    for store in &cfg.indexes {
        attach_gpu_index(&sub, store, dimension, cfg.segment_rows)?;
    }
    let workspace = Arc::new(gpu_workspace_for(&sub).map_err(|e| format!("{name}: {e}"))?);
    let scoring = scoring_cache.map(|directory| {
        gpu_scoring_calibration(directory, Arc::clone(&sub), Arc::clone(&cfg.descriptor), Arc::clone(&workspace))
            .map(Arc::new)
    }).transpose()?;
    let position = wiring.names.iter().position(|wired| *wired == name)
        .ok_or_else(|| format!("sub-engine {name} is not wired"))?;
    let notifier = wiring.topology.notifier(position)
        .ok_or_else(|| format!("no notifier for sub-engine {name}"))?;
    let own = wiring.ops_queue(QueueKind::Gpu);
    let shared = Some(wiring.ops_queue(Shared));
    let closer = StepCloser {
        own: Arc::clone(&own), shared: shared.clone(), counters: Arc::clone(&cfg.counters),
        device: DeviceClass::Gpu(cfg.ordinal),
    };
    let registry = Arc::new(ResourceRegistry::new(cfg.gpu.lifecycle.clone()));
    let mut slots: Vec<ResourceSlot> = Vec::new();
    let mut add_resource = |requirements: ResourceRequirements, limit: BatchLimit,
                            load_first: Vec<ModelId>, runner: Arc<dyn BatchRunner<ResidentStep>>|
     -> Result<(), String> {
        let key = cpu_resource_key(&requirements)
            .ok_or_else(|| format!("no {name} resource serves {requirements:?}"))?;
        let own_key = key.clone();
        let filter: PullFilter<OpMeta> = Arc::new(move |meta: &OpMeta| {
            let requirements = &meta.descriptor.params.requirements;
            gpu_op_accepted(requirements.kind, meta.descriptor.kind)
                && cpu_resource_key(requirements).as_deref() == Some(own_key.as_str())
        });
        let loader = GpuLaneLoader {
            sub: Arc::clone(&sub), runner, own: Arc::clone(&own), shared: shared.clone(), filter,
            completion: Arc::clone(&wiring.completion), limit, notifier: notifier.clone(),
            kind: requirements.kind, encoders: load_first,
        };
        registry.register(key.clone(), Vram, Arc::new(loader))
            .map_err(|e| format!("{name} resource {key}: {e:?}"))?;
        slots.push(ResourceSlot { key, requirements });
        Ok(())
    };
    let for_model = |kind| {
        ResourceRequirements::new(kind, Any).with_model(cfg.model.clone())
    };
    let load_first: Vec<ModelId> = encoders.iter().map(|(_, model)| model.clone()).collect();
    add_resource(
        for_model(Encoder),
        Tokens {
            token_budget: cfg.token_budget, max_seq_len: cfg.descriptor.max_seq_len, pad_token_id: 0,
        },
        load_first,
        Arc::new(GpuEncodeRunner {
            sub: Arc::clone(&sub), closer: closer.clone(), encoders, dimension,
            pending: Mutex::new(HashMap::new()), workspace: Some(Arc::clone(&workspace)),
        }),
    )?;
    for store in &cfg.indexes {
        let for_index = |kind| for_model(kind).with_index(store.id.clone());
        let writer = gpu_index_write_runner_for(&sub, Arc::clone(store), Arc::clone(&workspace),
            cfg.plans.clone(), closer.clone(), dimension)?;
        add_resource(for_index(ResourceKindIndex), Tasks(1), Vec::new(), Arc::new(writer))?;
        let mut scorer = gpu_score_runner_for(&sub, Arc::clone(store), Arc::clone(&workspace),
            closer.clone(), dimension, cfg.profiles.clone())?;
        scorer.calibration = scoring.clone();
        add_resource(for_index(Scorer), Tasks(1), Vec::new(), Arc::new(scorer))?;
    }
    let keys: Vec<ResourceKey> = slots.iter().map(|slot| slot.key.clone()).collect();
    let known: HashSet<ResourceKey> = keys.iter().cloned().collect();
    let resolver: ResourceResolver = Arc::new(move |requirements: &ResourceRequirements| {
        cpu_resource_key(requirements).filter(|key| known.contains(key))
    });
    let filter: PullFilter<OpMeta> = Arc::new(|meta: &OpMeta| {
        gpu_op_accepted(meta.descriptor.params.requirements.kind, meta.descriptor.kind)
    });
    let init = gpu_init_starter(cfg.ordinal, notifier);
    let aborted = gpu_aborted_router(Arc::clone(&registry), keys.clone(), Arc::clone(&devices));
    let router = gpu_finished_router(Arc::clone(&registry), keys, devices);
    let feed_loop = Arc::new(SubengineLoop::new(own, shared, registry, slots, resolver, filter, init));
    let feeds: FeedFactory = Arc::new(move || {
        let feed: Box<dyn FeedStep> = Box::new(Arc::clone(&feed_loop));
        vec![feed]
    });
    Ok(SubengineHandle::new(sub, DeviceKind::Gpu, feeds, router).with_abort(aborted))
}

pub(crate) fn gpu_aborted_router(
    registry: Arc<ResourceRegistry<GpuLaneResource<OpMeta, ResidentStep>>>,
    keys: Vec<ResourceKey>,
    devices: Arc<GpuDeviceManager>,
) -> FinishedRouter {
    Arc::new(move |mut lane| {
        let _devices = &devices;
        for key in &keys {
            let Some(resource) = registry.find(key) else { continue };
            let Some(handle) = resource.inner.lock().handle.clone() else { continue };
            if !handle.owns_tag(lane.tag) { continue; }
            match handle.abort_in_flight(lane) {
                Ok(tasks) => {
                    for mut task in tasks { task.abort_step(); }
                    return Ok(());
                }
                Err(unknown) => lane = unknown,
            }
        }
        Err(lane)
    })
}

pub(crate) fn gpu_finished_router(
    registry: Arc<ResourceRegistry<GpuLaneResource<OpMeta, ResidentStep>>>,
    keys: Vec<ResourceKey>,
    devices: Arc<GpuDeviceManager>,
) -> FinishedRouter {
    Arc::new(move |mut lane: FinishedLane| {
        let _devices = &devices;
        for key in &keys {
            let Some(resource) = registry.find(key) else { continue };
            let handle = resource.inner.lock().handle.clone();
            let Some(handle) = handle else { continue };
            if !handle.owns_tag(lane.tag) { continue; }
            match handle.on_finished(lane) {
                Ok(()) => return Ok(()),
                Err(unknown) => lane = unknown,
            }
        }
        Err(lane)
    })
}

pub(crate) fn gpu_init_starter(
    ordinal: u32,
    notifier: SubengineNotifier,
) -> InitStarter<GpuLaneResource<OpMeta, ResidentStep>> {
    Arc::new(move |ticket: LoadTicket<GpuLaneResource<OpMeta, ResidentStep>>| {
        let done = notifier.clone();
        let spawned = Builder::new().name(format!("gpu:{ordinal}:load")).spawn(move || {
            if let Err(e) = ticket.run(Instant::now()) {
                warn!("gpu:{ordinal}: loading a lane resource failed: {e:?}");
            }
            done.notify_init_done();
        });
        if let Err(e) = spawned {
            warn!("gpu:{ordinal}: no thread for loading a lane resource: {e}");
            notifier.notify_init_done();
        }
    })
}

pub(crate) fn gpu_scoring_calibration(
    directory: PathBuf,
    sub: Arc<GpuSubengine>,
    model: Arc<ModelDescriptor>,
    workspace: Arc<GpuWorkspace>,
) -> Result<GpuScoreCalibration, String> {
    let info = &sub.info;
    let device = get(info.ordinal as i32)
        .map_err(|error| format!("CUDA device: {error:?}"))?;
    let uuid = get_uuid(device)
        .map_err(|error| format!("CUDA device UUID: {error:?}"))?;
    let mut version = 0;
    let status = unsafe { cuDriverGetVersion(&mut version) };
    if status != CUresult::CUDA_SUCCESS {
        return Err(format!("CUDA driver version: {status:?}"));
    }
    let mut fingerprint = Fingerprint::detect(
        "gpu",
        &model.model_id,
        env!("CARGO_PKG_VERSION"),
        None,
    );
    fingerprint.subengine = format!("gpu-{}", info.ordinal);
    fingerprint.gpu_name = info.name.clone();
    fingerprint.compute_capability = format!(
        "{}.{}", info.compute_capability.major, info.compute_capability.minor
    );
    fingerprint.driver_version = version.to_string();
    fingerprint.execution = format!(
        "resident-dense-v1;{:?};{KERNEL_DENSE_DOT};f16-f32;dim={};max_seq={};rows={ROWSGpu};error={MAX_DEVIATIONGpu}",
        uuid.bytes, model.dimension, model.max_seq_len,
    );
    fingerprint.model_revision = model_revision(&model)?;
    let cache = ResourceCalibration::new(
        directory,
        fingerprint,
        true,
        supports_dense_profile,
    );
    let measure = Box::new(move |fingerprint: &Fingerprint| {
        let lane = sub
            .lanes
            .create(
                &lane_config(Query, sub.device(), sub.cfg.lane_workspace_bytes),
            )?;
        let measure = DenseMeasure::new(
            lane,
            Arc::clone(&sub.shared.kernels),
            Arc::clone(&workspace),
            model.dimension,
        )?;
        let mut capabilities = CapabilitySet::new();
        capabilities.add("kernel", RESOURCE);
        let config = CalibrationConfig {
            max_deviation: MAX_DEVIATIONGpu,
            full_product: true,
            max_attempts: 5,
            max_duration: Some(Duration::from_secs(2)),
            total_budget: Some(Duration::from_secs(6)),
            ..CalibrationConfig::default()
        };
        calibrate_record(
                &CalibrationRequest {
                    fingerprint: fingerprint.clone(),
                    model: (*model).clone(),
                    capabilities,
                    backend: Arc::new(MeasureBackend::new(Arc::new(measure))),
                    config,
                },
            )
            .map_err(|error| format!("GPU dense scoring calibration: {error}"))
    });
    Ok(GpuScoreCalibration {
        cache,
        measure,
    })
}
