use crate::a::abort_step::AbortStep;
use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::a::closed_gate::ClosedGate;
use crate::g::deferred_subengine::DeferredSubengine;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::n::engine_wiring::EngineWiring;
use crate::n::expansion::Expansion;
use crate::h::expansion_control::ExpansionControl;
use crate::g::gpu_completion::GpuCompletion;
use crate::a::index_id::IndexId;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::job_engine::JobEngine;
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
use crate::j::subengine_handle::SubengineHandle;
use crate::b::subengine_notifier::SubengineNotifier;
use crate::a::wake_wake::WakeWake;
use crate::i::worker_loop::WorkerLoop;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::b::build_worker_loop::build_worker_loop::build_worker_loop;
use crate::a::device_kind::DeviceKind::Gpu;
use crate::b::engine_error::EngineError::Config;
use crate::b::engine_error::EngineError::DuplicateIndex;
use crate::b::engine_error::EngineError::Planner as EngineErrorPlanner;
use crate::b::engine_error::EngineError::Pool;
use crate::b::engine_error::EngineError::Subengine as EngineErrorSubengine;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::job_engine::JobEngine::Handle as JobEngineHandle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::job_engine::JobEngine::Plain as JobEnginePlain;
use crate::p::subengine_spec::SubengineSpec::Factory;
use crate::p::subengine_spec::SubengineSpec::HandleFactory as SubengineSpecHandleFactory;
use crate::p::subengine_spec::SubengineSpec::Ready;
use crate::p::subengine_spec::SubengineSpec::ReadyHandle;
use std::clone::Clone;
use std::cmp::PartialEq;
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

impl<D, T, E, V, R, OE> EngineBuilder<D, T, E, V, R, OE>
where
    D: Send + 'static,
    T: Send + Sync + 'static,
    E: Send + Sync + 'static,
    V: AbortStep + Send + 'static,
    R: Send + 'static,
    OE: Send + 'static, {
    /// The explicit start call: validates, wires, initializes. Consumes the builder.
    pub(crate) fn start(self) -> Result<Engine<D, T, E, V, R, OE>, EngineError> {
        if self.models.is_empty() {
            return Err(Config {
                field: "model",
            });
        }
        let resolver = self
            .resolver
            .ok_or(Config {
                field: "task_resolver",
            })?;
        let values = self
            .values
            .ok_or(Config {
                field: "value_builder",
            })?;
        let plan_error = self
            .plan_error
            .ok_or(Config {
                field: "plan_error",
            })?;
        for (i, (id, _)) in self.indexes.iter().enumerate() {
            if self.indexes[..i].iter().any(|(other, _)| other == id) {
                return Err(DuplicateIndex(id.as_str().to_string()));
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
            builder = builder.model(model).map_err(EngineErrorPlanner)?;
        }
        builder = builder.default_model(&default_model).map_err(EngineErrorPlanner)?;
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
                Ready(s) => {
                    subengines.push(s);
                    handles.push(None);
                }
                ReadyHandle(h) => {
                    subengines.push(Arc::clone(h.subengine()));
                    handles.push(Some(h));
                }
                Factory(name, f) => {
                    let wrapper = DeferredSubengine::new(name.clone());
                    deferred.push(Arc::clone(&wrapper));
                    subengines.push(Arc::clone(&wrapper) as Arc<dyn Subengine>);
                    handles.push(None);
                    jobs.push((index, name, wrapper, JobEnginePlain(f)));
                }
                SubengineSpecHandleFactory(name, f) => {
                    let wrapper = DeferredSubengine::new(name.clone());
                    deferred.push(Arc::clone(&wrapper));
                    subengines.push(Arc::clone(&wrapper) as Arc<dyn Subengine>);
                    handles.push(None);
                    jobs.push((index, name, wrapper, JobEngineHandle(f)));
                }
            }
        }
        for s in &subengines {
            builder = builder.subengine(Arc::clone(s)).map_err(EngineErrorPlanner)?;
        }
        let planner = Arc::new(builder.build());
        let processor: Arc<Proc<D, T, E, V, R, OE>> = Processor::new(
            PlannerHandle(Arc::clone(&planner)),
        );
        let wake_target: Arc<OnceLock<NotifierWorker>> = Arc::new(OnceLock::new());
        let wake: WakeWake = {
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
            .ok_or_else(|| Pool(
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
                JobEnginePlain(f) => f(&wiring).map(|s| (s, None)),
                JobEngineHandle(f) => {
                    f(&wiring).map(|h| (Arc::clone(h.subengine()), Some(h)))
                }
            };
            let fail = |reason: String| EngineErrorSubengine {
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
        planner.start().map_err(EngineErrorPlanner)?;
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
        let has_gpu = routes.iter().any(|handle| handle.device() == Gpu);
        let notifier = processor
            .start_workers(
                cfg,
                has_gpu,
                |gpu_worker| {
                    build_worker_loop(
                        gpu_worker,
                        &routes,
                        &completion,
                        Expansion {
                            processor: Arc::downgrade(&processor),
                            topology: Arc::clone(&topology),
                            control: Arc::clone(&control),
                            gate: Arc::clone(&gate),
                            plan_error: Arc::clone(&plan_error),
                        },
                    )
                },
            )
            .map_err(|e| Pool(e.to_string()))?;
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
            shutdown_done: Mutex::new(false),
        })
    }
}

#[cfg(test)]
#[path = "test/impl_engine_builder_start.rs"]
mod tests;
