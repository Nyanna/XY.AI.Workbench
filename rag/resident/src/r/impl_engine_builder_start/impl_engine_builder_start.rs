use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::a::closed_gate::ClosedGate;
use crate::g::deferred_subengine::DeferredSubengine;
use crate::a::device_kind::DeviceKind;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::n::engine_wiring::EngineWiring;
use crate::j::engine_work::EngineWork;
use crate::a::expand_step::ExpandStep;
use crate::n::expansion::Expansion;
use crate::h::expansion_control::ExpansionControl;
use crate::g::finished_handler::FinishedHandler;
use crate::f::finished_lane::FinishedLane;
use crate::g::gpu_completion::GpuCompletion;
use crate::o::handle_factory::HandleFactory;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::model_registry::ModelRegistry;
use crate::c::notification_topology::NotificationTopology;
use crate::a::notifier_worker::NotifierWorker;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::l::planner_handle::PlannerHandle;
use crate::a::pool_config::PoolConfig;
use crate::a::pool_error::PoolError;
use crate::m::proc::Proc;
use crate::i::processor::Processor;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::subengine::Subengine;
use crate::o::subengine_factory::SubengineFactory;
use crate::j::subengine_handle::SubengineHandle;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::p::subengine_spec::SubengineSpec;
use crate::a::wake::Wake;
use crate::i::worker_loop::WorkerLoop;
use crate::d::worker_pool::WorkerPool;
use log::warn;
use std::boxed::Box;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::iter::Extend;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::marker::Send;
use std::marker::Sync;
use std::ops::Fn;
use std::ops::FnOnce;
use std::ops::Index;
use std::ops::IndexMut;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::OnceLock;
use std::vec::Vec;
use crate::a::abort_step::AbortStep;
impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static,
{
    /// The explicit start call: validates, wires, initializes. Consumes the builder.
    pub(crate) fn start(self) -> Result<Engine<D, T, E, V, R, OE>, EngineError> {
        if self.models.is_empty() {
            return Err(EngineError::Config {
                field: "model",
            });
        }
        let resolver = self
            .resolver
            .ok_or(EngineError::Config {
                field: "task_resolver",
            })?;
        let values = self
            .values
            .ok_or(EngineError::Config {
                field: "value_builder",
            })?;
        let plan_error = self
            .plan_error
            .ok_or(EngineError::Config {
                field: "plan_error",
            })?;
        for (i, (id, _)) in self.indexes.iter().enumerate() {
            if self.indexes[..i].iter().any(|(other, _)| other == id) {
                return Err(EngineError::DuplicateIndex(id.as_str().to_string()));
            }
        }
        let registry = self
            .registry
            .unwrap_or_else(|| Arc::new(ModelRegistry::with_builtin()));
        let default_model = self
            .default_model
            .unwrap_or_else(|| self.models[0].model_id.clone());
        let mut builder = PlannerBuilder::new(registry, resolver, values);
        for model in self.models {
            builder = builder.model(model).map_err(EngineError::Planner)?;
        }
        builder = builder.default_model(&default_model).map_err(EngineError::Planner)?;
        for (id, _) in &self.indexes {
            builder = builder.index(id.clone());
        }
        let mut subengines: Vec<Arc<dyn Subengine>> = Vec::with_capacity(
            self.subengines.len(),
        );
        let mut handles: Vec<Option<SubengineHandle>> = Vec::with_capacity(
            self.subengines.len(),
        );
        let mut deferred: Vec<Arc<DeferredSubengine>> = Vec::new();
        let mut jobs: Vec<
            (usize, String, Arc<DeferredSubengine>, JobEngine<D, T, E, V, R, OE>),
        > = Vec::new();
        for spec in self.subengines {
            let index = subengines.len();
            match spec {
                SubengineSpec::Ready(s) => {
                    subengines.push(s);
                    handles.push(None);
                }
                SubengineSpec::ReadyHandle(h) => {
                    subengines.push(Arc::clone(h.subengine()));
                    handles.push(Some(h));
                }
                SubengineSpec::Factory(name, f) => {
                    let wrapper = DeferredSubengine::new(name.clone());
                    deferred.push(Arc::clone(&wrapper));
                    subengines.push(Arc::clone(&wrapper) as Arc<dyn Subengine>);
                    handles.push(None);
                    jobs.push((index, name, wrapper, JobEngine::Plain(f)));
                }
                SubengineSpec::HandleFactory(name, f) => {
                    let wrapper = DeferredSubengine::new(name.clone());
                    deferred.push(Arc::clone(&wrapper));
                    subengines.push(Arc::clone(&wrapper) as Arc<dyn Subengine>);
                    handles.push(None);
                    jobs.push((index, name, wrapper, JobEngine::Handle(f)));
                }
            }
        }
        for s in &subengines {
            builder = builder.subengine(Arc::clone(s)).map_err(EngineError::Planner)?;
        }
        let planner = Arc::new(builder.build());
        let processor: Arc<Proc<D, T, E, V, R, OE>> = Processor::new(
            PlannerHandle(Arc::clone(&planner)),
        );
        let wake_target: Arc<OnceLock<NotifierWorker>> = Arc::new(OnceLock::new());
        let wake: Wake = {
            let target = Arc::clone(&wake_target);
            Arc::new(move || {
                if let Some(n) = target.get() {
                    n.notify();
                }
            })
        };
        let names: Vec<String> = subengines.iter().map(|s| s.name()).collect();
        let topology = Arc::new(NotificationTopology::new(names.len() + 1, wake));
        let completion_notifier = topology
            .notifier(names.len())
            .ok_or_else(|| EngineError::Pool(
                "notification topology too small".to_string(),
            ))?;
        let completion = Arc::new(GpuCompletion::new(completion_notifier));
        let control = Arc::new(ExpansionControl::new());
        let wiring = EngineWiring {
            processor: Arc::clone(&processor),
            planner: Arc::clone(&planner),
            topology: Arc::clone(&topology),
            completion: Arc::clone(&completion),
            control: Arc::clone(&control),
            names,
            plan_error: Arc::clone(&plan_error),
            batch_probe: self.batch_probe,
        };
        for (index, name, wrapper, job) in jobs {
            let created = match job {
                JobEngine::Plain(f) => f(&wiring).map(|s| (s, None)),
                JobEngine::Handle(f) => {
                    f(&wiring).map(|h| (Arc::clone(h.subengine()), Some(h)))
                }
            };
            let fail = |reason: String| EngineError::Subengine {
                name: name.clone(),
                reason,
            };
            let (instance, handle) = created.map_err(fail)?;
            if instance.name() != name {
                return Err(
                    fail(
                        format!(
                            "configured name differs from the sub-engine name '{}'",
                            instance.name()
                        ),
                    ),
                );
            }
            wrapper.bind(instance);
            handles[index] = handle;
        }
        planner.start().map_err(EngineError::Planner)?;
        let cfg = self
            .workers
            .unwrap_or(PoolConfig {
                min_workers: 1,
                max_workers: None,
            });
        let gate = Arc::new(ClosedGate::new());
        let routes: Arc<Vec<SubengineHandle>> = Arc::new(
            handles.into_iter().flatten().collect(),
        );
        let dispatch_gate = routes
            .iter()
            .any(|h| h.device() == DeviceKind::Gpu)
            .then(|| Arc::new(Mutex::new(())));
        let loops = (0..cfg.effective_workers())
            .map(|_| {
                let mut worker = build_worker_loop(
                    &routes,
                    &completion,
                    Expansion {
                        processor: Arc::clone(&processor),
                        topology: Arc::clone(&topology),
                        control: Arc::clone(&control),
                        gate: Arc::clone(&gate),
                        plan_error: Arc::clone(&plan_error),
                    },
                );
                worker.dispatch_gate = dispatch_gate.clone();
                worker.expansion_quantum = 32;
                Mutex::new(worker)
            })
            .collect();
        let pool = WorkerPool::start(cfg, Arc::new(EngineWork { loops }))
            .map_err(|e| EngineError::Pool(e.to_string()))?;
        let notifier = pool.notifier();
        let _ = wake_target.set(notifier.clone());
        Ok(Engine {
            processor,
            planner,
            wiring,
            notifier,
            gate,
            indexes: self.indexes,
            subengines: Mutex::new(subengines),
            deferred,
            routes,
            pool: Mutex::new(Some(pool)),
            shutdown_done: Mutex::new(false),
        })
    }
}
pub(crate) enum JobEngine<D, T, E, V, R, OE> {
    Plain(SubengineFactory<D, T, E, V, R, OE>),
    Handle(HandleFactory<D, T, E, V, R, OE>),
}
pub(crate) fn build_worker_loop<X: ExpandStep + 'static>(
    routes: &Arc<Vec<SubengineHandle>>,
    completion: &Arc<GpuCompletion>,
    expand: X,
) -> WorkerLoop {
    let mut gpu_feeds = Vec::new();
    let mut cpu_feeds = Vec::new();
    for handle in routes.iter() {
        let feeds = handle.feeds_for_worker();
        if handle.device() == DeviceKind::Gpu {
            gpu_feeds.extend(feeds);
        } else {
            cpu_feeds.extend(feeds);
        }
    }
    let routes = Arc::clone(routes);
    let on_finished: FinishedHandler = Box::new(move |mut lane| {
        for handle in routes.iter() {
            match handle.on_finished(lane) {
                Ok(()) => return,
                Err(unhandled) => lane = unhandled,
            }
        }
        log::warn!("finished lane with tag {} belongs to no sub-engine", lane.tag);
    });
    WorkerLoop::new(
        Arc::clone(completion),
        on_finished,
        gpu_feeds,
        cpu_feeds,
        Box::new(expand),
    )
}
