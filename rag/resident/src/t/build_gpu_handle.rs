use crate::a::batch_limit::BatchLimit;
use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::memory_class::MemoryClass;
use crate::a::model_id::ModelId;
use crate::a::pull_filter::PullFilter;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_key_type::ResourceKey;
use crate::a::resource_kind::ResourceKind;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::cuda_backend::CudaBackend;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::batch_runner::BatchRunner;
use crate::f::gpu_backend_backend::GpuBackendBackend;
use crate::f::gpu_device_manager_config::GpuDeviceManagerConfig;
use crate::f::resource_resolver::ResourceResolver;
use crate::f::resource_slot::ResourceSlot;
use crate::f::step_output::StepOutput;
use crate::f::subengine::Subengine;
use crate::g::subengine_loop::SubengineLoop;
use crate::h::feed_step::FeedStep;
use crate::h::op_meta::OpMeta;
use crate::i::feed_factory::FeedFactory;
use crate::j::subengine_handle::SubengineHandle;
use crate::n::engine_wiring::EngineWiring;
use crate::q::gpu_device_manager::GpuDeviceManager;
use crate::t::attach_gpu_index::attach_gpu_index;
use crate::t::cpu_resource_key::cpu_resource_key;
use crate::t::device_class::DeviceClass;
use crate::t::gpu_encode_runner::GpuEncodeRunner;
use crate::t::gpu_finished_router::gpu_finished_router;
use crate::t::gpu_index_write_runner_for::gpu_index_write_runner_for;
use crate::t::gpu_init_starter::gpu_init_starter;
use crate::t::gpu_lane_loader::GpuLaneLoader;
use crate::t::gpu_op_accepted::gpu_op_accepted;
use crate::t::gpu_score_runner_for::gpu_score_runner_for;
use crate::t::gpu_setup::GpuSetup;
use crate::t::gpu_shared_for::gpu_shared_for;
use crate::t::gpu_subengine_name::gpu_subengine_name;
use crate::t::gpu_workspace_for::gpu_workspace_for;
use crate::t::register_gpu_encoders::register_gpu_encoders;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::step_closer::StepCloser;
use std::boxed::Box;
use std::clone::Clone;
use std::collections::HashMap;
use std::collections::HashSet;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::sync::Mutex;
use std::vec::Vec;
use crate::t::gpu_aborted_router::gpu_aborted_router;
/// Builds the GPU sub-engine of `cfg.ordinal` over a device manager of its own: reserves the
/// arenas, registers an encoder per compute dtype, attaches the indexes and registers one lane
/// resource for the encoder and two per index, all fed by one loop over the engine's GPU and
/// shared operation queues. Finished lanes are routed back to the resource that launched them.
pub(crate) fn build_gpu_handle(
    cfg: GpuSetup,
    wiring: &EngineWiring<
        ResidentTask,
        StepOutput,
        ResidentTaskError,
        ResidentStep,
        (),
        (),
    >,
) -> Result<SubengineHandle, String> {
    let name = gpu_subengine_name(cfg.ordinal);
    let backend = Arc::new(CudaBackend::new());
    let shared = gpu_shared_for(cfg.ordinal, &cfg.work_dir)
        .map_err(|e| format!("{name}: {e}"))?;
    let devices = GpuDeviceManager::new(
            backend as Arc<dyn GpuBackendBackend>,
            shared,
            GpuDeviceManagerConfig {
                devices: Some(vec![cfg.ordinal]),
                gpu: cfg.gpu.clone(),
            },
        )
        .map_err(|e| format!("{name}: {e:?}"))?;
    let devices = Arc::new(devices);
    let sub = devices
        .subengine(cfg.ordinal)
        .ok_or_else(|| format!("{name} is not usable"))?;
    sub.activate().map_err(|e| format!("{name}: arena reservation: {e}"))?;
    let encoders = register_gpu_encoders(
        &sub,
        &cfg.model,
        &cfg.descriptor,
        &cfg.encoder_dtypes,
    )?;
    let dimension = cfg.descriptor.dimension;
    for store in &cfg.indexes {
        attach_gpu_index(&sub, store, dimension, cfg.segment_rows)?;
    }
    let workspace = Arc::new(
        gpu_workspace_for(&sub).map_err(|e| format!("{name}: {e}"))?,
    );
    let position = wiring
        .names
        .iter()
        .position(|wired| *wired == name)
        .ok_or_else(|| format!("sub-engine {name} is not wired"))?;
    let notifier = wiring
        .topology
        .notifier(position)
        .ok_or_else(|| format!("no notifier for sub-engine {name}"))?;
    let own = wiring.ops_queue(QueueKind::Gpu);
    let shared = Some(wiring.ops_queue(QueueKind::Shared));
    let closer = StepCloser {
        own: Arc::clone(&own),
        shared: shared.clone(),
        counters: Arc::clone(&cfg.counters),
        device: DeviceClass::Gpu(cfg.ordinal),
    };
    let registry = Arc::new(ResourceRegistry::new(cfg.gpu.lifecycle.clone()));
    let mut slots: Vec<ResourceSlot> = Vec::new();
    let mut add_resource = |
        requirements: ResourceRequirements,
        limit: BatchLimit,
        load_first: Vec<ModelId>,
        runner: Arc<dyn BatchRunner<ResidentStep>>,
    | -> Result<(), String> {
        let key = cpu_resource_key(&requirements)
            .ok_or_else(|| format!("no {name} resource serves {requirements:?}"))?;
        let own_key = key.clone();
        let filter: PullFilter<OpMeta> = Arc::new(move |meta: &OpMeta| {
            let requirements = &meta.descriptor.params.requirements;
            gpu_op_accepted(requirements.kind, meta.descriptor.kind)
                && cpu_resource_key(requirements).as_deref() == Some(own_key.as_str())
        });
        let loader = GpuLaneLoader {
            sub: Arc::clone(&sub),
            runner,
            own: Arc::clone(&own),
            shared: shared.clone(),
            filter,
            completion: Arc::clone(&wiring.completion),
            limit,
            notifier: notifier.clone(),
            kind: requirements.kind,
            encoders: load_first,
        };
        registry
            .register(key.clone(), MemoryClass::Vram, Arc::new(loader))
            .map_err(|e| format!("{name} resource {key}: {e:?}"))?;
        slots.push(ResourceSlot { key, requirements });
        Ok(())
    };
    let for_model = |kind| {
        ResourceRequirements::new(kind, ExecutionEnvironment::Any)
            .with_model(cfg.model.clone())
    };
    let load_first: Vec<ModelId> = encoders
        .iter()
        .map(|(_, model)| model.clone())
        .collect();
    add_resource(
        for_model(ResourceKind::Encoder),
        BatchLimit::Tokens {
            token_budget: cfg.token_budget,
            max_seq_len: cfg.descriptor.max_seq_len,
            pad_token_id: 0,
        },
        load_first,
        Arc::new(GpuEncodeRunner {
            sub: Arc::clone(&sub),
            closer: closer.clone(),
            encoders,
            dimension,
            pending: Mutex::new(HashMap::new()),
            workspace: Some(Arc::clone(&workspace)),
        }),
    )?;
    for store in &cfg.indexes {
        let for_index = |kind| for_model(kind).with_index(store.id.clone());
        let writer = gpu_index_write_runner_for(
            &sub,
            Arc::clone(store),
            Arc::clone(&workspace),
            cfg.plans.clone(),
            closer.clone(),
            dimension,
        )?;
        add_resource(
            for_index(ResourceKind::Index),
            BatchLimit::Tasks(1),
            Vec::new(),
            Arc::new(writer),
        )?;
        let scorer = gpu_score_runner_for(
            &sub,
            Arc::clone(store),
            Arc::clone(&workspace),
            closer.clone(),
            dimension,
            cfg.profiles.clone(),
        )?;
        add_resource(
            for_index(ResourceKind::Scorer),
            BatchLimit::Tasks(1),
            Vec::new(),
            Arc::new(scorer),
        )?;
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
    let aborted = gpu_aborted_router(
        Arc::clone(&registry),
        keys.clone(),
        Arc::clone(&devices),
    );
    let router = gpu_finished_router(Arc::clone(&registry), keys, devices);
    let feed_loop = Arc::new(
        SubengineLoop::new(own, shared, registry, slots, resolver, filter, init),
    );
    let feeds: FeedFactory = Arc::new(move || {
        vec![Box::new(Arc::clone(& feed_loop)) as Box < dyn FeedStep >]
    });
    Ok(SubengineHandle::new(sub, DeviceKind::Gpu, feeds, router).with_abort(aborted))
}
