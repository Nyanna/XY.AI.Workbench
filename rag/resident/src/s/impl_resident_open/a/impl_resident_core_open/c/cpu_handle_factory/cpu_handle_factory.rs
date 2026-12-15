use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use crate::a::batch_limit::BatchLimit;
use crate::a::device_class::DeviceClass;
use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::a::memory_class::MemoryClass;
use crate::a::model_id::ModelId;
use crate::a::pull_filter::PullFilter;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_key::ResourceKey;
use crate::a::resource_kind::ResourceKind;
use crate::b::resident_task_error::ResidentTaskError;
use crate::c::resident_task::ResidentTask;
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
use crate::h::cpu_lane_resource::CpuLaneResource;
use crate::h::feed_step::FeedStep;
use crate::h::op_meta::OpMeta;
use crate::i::feed_factory::FeedFactory;
use crate::j::cpu_subengine::CpuSubengine;
use crate::j::subengine_handle::SubengineHandle;
use crate::m::resident_step::ResidentStep;
use crate::n::cpu_lane_loader::CpuLaneLoader;
use crate::n::cpu_scoring_calibration::CpuScoringCalibration;
use crate::n::engine_wiring::EngineWiring;
use crate::n::step_closer::StepCloser;
use crate::o::encode_runner::EncodeRunner;
use crate::o::handle_factory::HandleFactory;
use crate::o::index_write_runner::IndexWriteRunner;
use crate::o::score_runner::ScoreRunner;
use crate::o::tokenize_runner::TokenizeRunner;
use crate::r::impl_batch_runner_for_score_runner::impl_batch_runner_for_score_runner::CalibratedScoreRunner;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_deps::CpuDeps;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_op_accepted::cpu_op_accepted;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_resource_key::cpu_resource_key;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_subengine_name::CPU_SUBENGINE_NAME;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::cpu_setup::CpuSetup;
use super::a::cpu_subengine_config::CpuSubengineConfig;
use crate::a::batch_limit::BatchLimit::Tasks;
use crate::a::batch_limit::BatchLimit::Tokens;
use crate::a::execution_environment::ExecutionEnvironment::Any;
use crate::a::memory_class::MemoryClass::Ram;
use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;
use crate::a::resource_kind::ResourceKind::Scorer;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use log::warn;

pub(crate) fn cpu_handle_factory(
    cfg: CpuSetup,
    deps: CpuDeps,
) -> HandleFactory<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()> {
    cpu_handle_factory_with_scoring(cfg, deps, None)
}

pub(crate) fn cpu_handle_factory_with_scoring(
    cfg: CpuSetup,
    deps: CpuDeps,
    scoring_cache: Option<PathBuf>,
) -> HandleFactory<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()> {
    Box::new(move |wiring| build_cpu_handle(cfg, deps, wiring, scoring_cache))
}

fn build_cpu_handle(
    cfg: CpuSetup,
    deps: CpuDeps,
    wiring: &EngineWiring<ResidentTask, StepOutput, ResidentTaskError, ResidentStep, (), ()>,
    scoring_cache: Option<PathBuf>,
) -> Result<SubengineHandle, String> {
    let config = CpuSubengineConfig::new(CPU_SUBENGINE_NAME);
    let lifecycle = config.lifecycle.clone();
    let sub = CpuSubengine::new(config, deps)
        .map_err(|e| format!("cpu sub-engine: {e}"))?;
    sub.register_model(cfg.model.clone(), cfg.setup.clone())
        .map_err(|e| format!("model {}: {e}", cfg.model))?;
    let position = wiring.names.iter().position(|name| name == CPU_SUBENGINE_NAME)
        .ok_or_else(|| format!("sub-engine {CPU_SUBENGINE_NAME} is not wired"))?;
    let notifier = wiring.topology.notifier(position)
        .ok_or_else(|| format!("no notifier for sub-engine {CPU_SUBENGINE_NAME}"))?;
    let own = wiring.ops_queue(QueueKind::Cpu);
    let shared = Some(wiring.ops_queue(Shared));
    let closer = StepCloser {
        own: Arc::clone(&own), shared: shared.clone(), counters: Arc::clone(&cfg.counters),
        device: DeviceClass::Cpu,
    };
    let dimension = cfg.setup.descriptor.dimension;
    let scoring = scoring_cache.map(|dir| {
        CpuScoringCalibration::new(dir, Arc::clone(&cfg.setup.descriptor), Arc::clone(&sub.kernels))
            .map(Arc::new)
    }).transpose()?;
    let registry = Arc::new(ResourceRegistry::new(lifecycle));
    let mut slots: Vec<ResourceSlot> = Vec::new();
    let mut add_resource = |requirements: ResourceRequirements, limit: BatchLimit,
                            pad_model: Option<ModelId>, runner: Arc<dyn BatchRunner<ResidentStep>>|
     -> Result<(), String> {
        let key = cpu_resource_key(&requirements)
            .ok_or_else(|| format!("no CPU resource serves {requirements:?}"))?;
        let own_key = key.clone();
        let filter: PullFilter<OpMeta> = Arc::new(move |meta: &OpMeta| {
            let requirements = &meta.descriptor.params.requirements;
            cpu_op_accepted(requirements.kind, meta.descriptor.kind)
                && cpu_resource_key(requirements).as_deref() == Some(own_key.as_str())
        });
        let loader = CpuLaneLoader {
            sub: Arc::clone(&sub), runner, own: Arc::clone(&own), shared: shared.clone(),
            filter, limit, notifier: notifier.clone(), kind: requirements.kind, pad_model,
        };
        registry.register(key.clone(), Ram, Arc::new(loader))
            .map_err(|e| format!("CPU resource {key}: {e:?}"))?;
        slots.push(ResourceSlot { key, requirements });
        Ok(())
    };
    let for_model = |kind| {
        ResourceRequirements::new(kind, Any).with_model(cfg.model.clone())
    };
    add_resource(
        for_model(Tokenizer), Tasks(cfg.tokenize_batch.max(1)), None,
        Arc::new(TokenizeRunner { sub: Arc::clone(&sub), closer: closer.clone() }),
    )?;
    if cfg.encode {
        add_resource(
            for_model(Encoder),
            Tokens {
                token_budget: cfg.token_budget, max_seq_len: cfg.setup.descriptor.max_seq_len, pad_token_id: 0,
            },
            Some(cfg.model.clone()),
            Arc::new(EncodeRunner { sub: Arc::clone(&sub), closer: closer.clone(), dimension }),
        )?;
    }
    for store in &cfg.indexes {
        let for_index = |kind| for_model(kind).with_index(store.id.clone());
        add_resource(
            for_index(Index), Tasks(1), None,
            Arc::new(IndexWriteRunner { store: Arc::clone(store), plans: cfg.plans.clone(), closer: closer.clone(), dimension }),
        )?;
        let reference = ScoreRunner { store: Arc::clone(store), closer: closer.clone() };
        let runner: Arc<dyn BatchRunner<ResidentStep>> = match &scoring {
            Some(calibration) => Arc::new(CalibratedScoreRunner { runner: reference, calibration: Arc::clone(calibration) }),
            None => Arc::new(reference),
        };
        add_resource(for_index(Scorer), Tasks(1), None, runner)?;
    }
    let keys: HashSet<ResourceKey> = slots.iter().map(|slot| slot.key.clone()).collect();
    let resolver: ResourceResolver = Arc::new(move |requirements: &ResourceRequirements| {
        cpu_resource_key(requirements).filter(|key| keys.contains(key))
    });
    let filter: PullFilter<OpMeta> = Arc::new(|meta: &OpMeta| {
        cpu_op_accepted(meta.descriptor.params.requirements.kind, meta.descriptor.kind)
    });
    let init: InitStarter<CpuLaneResource<OpMeta, ResidentStep>> = Arc::new(move |ticket| {
        if let Err(e) = ticket.run(Instant::now()) {
            warn!("cpu sub-engine: loading a lane resource failed: {e:?}");
        }
        notifier.notify_init_done();
    });
    let feed_loop = Arc::new(SubengineLoop::new(own, shared, registry, slots, resolver, filter, init));
    let feeds: FeedFactory = Arc::new(move || {
        let feed: Box<dyn FeedStep> = Box::new(Arc::clone(&feed_loop));
        vec![feed]
    });
    let router: FinishedRouter = Arc::new(|lane: FinishedLane| Err(lane));
    Ok(SubengineHandle::new(sub, DeviceKind::CpuKind, feeds, router))
}
