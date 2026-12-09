use crate::a::batch_limit::BatchLimit;
use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::memory_class::MemoryClass;
use crate::a::model_id::ModelId;
use crate::a::pull_filter::PullFilter;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_key_type::ResourceKey;
use crate::a::resource_kind::ResourceKind;
use crate::d::cpu_subengine_config::CpuSubengineConfig;
use crate::d::load_ticket::LoadTicket;
use crate::d::resource_registry::ResourceRegistry;
use crate::e::init_starter::InitStarter;
use crate::e::resource_requirements::ResourceRequirements;
use crate::f::batch_runner::BatchRunner;
use crate::f::finished_lane::FinishedLane;
use crate::f::resource_resolver::ResourceResolver;
use crate::f::resource_slot::ResourceSlot;
use crate::f::step_output::StepOutput;
use crate::g::finished_router::FinishedRouter;
use crate::g::subengine_loop::SubengineLoop;
use crate::h::feed_step::FeedStep;
use crate::h::op_meta::OpMeta;
use crate::i::feed_factory::FeedFactory;
use crate::j::cpu_subengine::CpuSubengine;
use crate::j::subengine_handle::SubengineHandle;
use crate::l::impl_cpu_subengine_new::a::cpu_deps::CpuDeps;
use crate::n::engine_wiring::EngineWiring;
use crate::t::cpu_lane_loader::CpuLaneLoader;
use crate::t::cpu_op_accepted::cpu_op_accepted;
use crate::t::cpu_resource_key::cpu_resource_key;
use crate::t::cpu_setup::CpuSetup;
use crate::t::cpu_subengine_name::CPU_SUBENGINE_NAME;
use crate::t::encode_runner::EncodeRunner;
use crate::t::index_write_runner::IndexWriteRunner;
use crate::t::resident_engine_types::ResidentStep;
use crate::t::resident_task::ResidentTask;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::score_runner::ScoreRunner;
use crate::t::tokenize_runner::TokenizeRunner;
use std::clone::Clone;
use std::collections::HashSet;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::sync::Arc;
use std::time::Instant;
use std::vec::Vec;
use crate::t::step_closer::StepCloser;
use crate::t::device_class::DeviceClass;
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::d::background_pool::BackgroundPool;
use crate::r::impl_engine_builder_start::a::impl_pool_config_effective_workers::a::default_max_workers::default_max_workers;
/// Builds the CPU sub-engine with one lane resource per CPU resource key, all fed by one
/// loop over the engine's CPU and shared operation queues.
pub(crate) fn build_cpu_handle(
    cfg: CpuSetup,
    deps: CpuDeps,
    wiring: &EngineWiring<
        ResidentTask,
        StepOutput,
        ResidentTaskError,
        ResidentStep,
        (),
        (),
    >,
) -> Result<SubengineHandle, String> {
    let config = CpuSubengineConfig::new(CPU_SUBENGINE_NAME);
    let lifecycle = config.lifecycle.clone();
    let sub = CpuSubengine::new(config, deps)
        .map_err(|e| format!("cpu sub-engine: {e}"))?;
    sub.register_model(cfg.model.clone(), cfg.setup.clone())
        .map_err(|e| format!("model {}: {e}", cfg.model))?;
    let position = wiring
        .names
        .iter()
        .position(|name| name == CPU_SUBENGINE_NAME)
        .ok_or_else(|| format!("sub-engine {CPU_SUBENGINE_NAME} is not wired"))?;
    let notifier = wiring
        .topology
        .notifier(position)
        .ok_or_else(|| format!("no notifier for sub-engine {CPU_SUBENGINE_NAME}"))?;
    let executor = cfg
        .parallel_gpu
        .then(|| BackgroundPool::new("resident-cpu-encoder", cpu_encoder_workers()))
        .transpose()
        .map_err(|e| format!("cpu encoder worker: {e}"))?
        .map(Arc::new);
    let own = wiring.ops_queue(QueueKind::Cpu);
    let shared = Some(wiring.ops_queue(QueueKind::Shared));
    let closer = StepCloser {
        own: Arc::clone(&own),
        shared: shared.clone(),
        counters: Arc::clone(&cfg.counters),
        device: DeviceClass::Cpu,
    };
    let dimension = cfg.setup.descriptor.dimension;
    let registry = Arc::new(ResourceRegistry::new(lifecycle));
    let mut slots: Vec<ResourceSlot> = Vec::new();
    let mut add_resource = |
        requirements: ResourceRequirements,
        limit: BatchLimit,
        pad_model: Option<ModelId>,
        runner: Arc<dyn BatchRunner<ResidentStep>>,
    | -> Result<(), String> {
        let key = cpu_resource_key(&requirements)
            .ok_or_else(|| format!("no cpu resource serves {requirements:?}"))?;
        let own_key = key.clone();
        let filter: PullFilter<OpMeta> = Arc::new(move |meta: &OpMeta| {
            let requirements = &meta.descriptor.params.requirements;
            cpu_op_accepted(requirements.kind, meta.descriptor.kind)
                && cpu_resource_key(requirements).as_deref() == Some(own_key.as_str())
        });
        let loader = CpuLaneLoader {
            sub: Arc::clone(&sub),
            runner,
            own: Arc::clone(&own),
            shared: shared.clone(),
            filter,
            limit,
            notifier: notifier.clone(),
            kind: requirements.kind,
            executor: executor
                .as_ref()
                .filter(|_| requirements.kind == ResourceKind::Encoder)
                .map(Arc::downgrade),
            pad_model,
        };
        registry
            .register(key.clone(), MemoryClass::Ram, Arc::new(loader))
            .map_err(|e| format!("cpu resource {key}: {e:?}"))?;
        slots.push(ResourceSlot { key, requirements });
        Ok(())
    };
    let for_model = |kind| {
        ResourceRequirements::new(kind, ExecutionEnvironment::Any)
            .with_model(cfg.model.clone())
    };
    add_resource(
        for_model(ResourceKind::Tokenizer),
        BatchLimit::Tasks(cfg.tokenize_batch.max(1)),
        None,
        Arc::new(TokenizeRunner {
            sub: Arc::clone(&sub),
            closer: closer.clone(),
        }),
    )?;
    if cfg.encode {
        add_resource(
            for_model(ResourceKind::Encoder),
            BatchLimit::Tokens {
                token_budget: cfg.token_budget,
                max_seq_len: cfg.setup.descriptor.max_seq_len,
                pad_token_id: 0,
            },
            Some(cfg.model.clone()),
            Arc::new(EncodeRunner {
                sub: Arc::clone(&sub),
                closer: closer.clone(),
                dimension,
            }),
        )?;
    }
    for store in &cfg.indexes {
        let for_index = |kind| for_model(kind).with_index(store.id.clone());
        add_resource(
            for_index(ResourceKind::Index),
            BatchLimit::Tasks(1),
            None,
            Arc::new(IndexWriteRunner {
                store: Arc::clone(store),
                plans: cfg.plans.clone(),
                closer: closer.clone(),
                dimension,
            }),
        )?;
        add_resource(
            for_index(ResourceKind::Scorer),
            BatchLimit::Tasks(1),
            None,
            Arc::new(ScoreRunner {
                store: Arc::clone(store),
                closer: closer.clone(),
            }),
        )?;
    }
    let keys: HashSet<ResourceKey> = slots.iter().map(|slot| slot.key.clone()).collect();
    let resolver: ResourceResolver = Arc::new(move |requirements: &ResourceRequirements| {
        cpu_resource_key(requirements).filter(|key| keys.contains(key))
    });
    let filter: PullFilter<OpMeta> = Arc::new(|meta: &OpMeta| {
        cpu_op_accepted(meta.descriptor.params.requirements.kind, meta.descriptor.kind)
    });
    let init: InitStarter<CpuLaneResource<OpMeta, ResidentStep>> = Arc::new(move |
        ticket: LoadTicket<CpuLaneResource<OpMeta, ResidentStep>>|
    {
        if let Err(e) = ticket.run(Instant::now()) {
            log::warn!("cpu sub-engine: loading a lane resource failed: {e:?}");
        }
        notifier.notify_init_done();
    });
    let feed_loop = Arc::new(
        SubengineLoop::new(own, shared, registry, slots, resolver, filter, init),
    );
    let feeds: FeedFactory = Arc::new(move || {
        vec![Box::new(Arc::clone(& feed_loop)) as Box < dyn FeedStep >]
    });
    let router: FinishedRouter = Arc::new(|lane: FinishedLane| Err(lane));
    let mut handle = SubengineHandle::new(sub, DeviceKind::Cpu, feeds, router);
    handle.cpu_executor = executor;
    Ok(handle)
}
fn cpu_encoder_workers() -> usize {
    (default_max_workers() / candle_core::utils::get_num_threads().max(1)).max(1)
}
