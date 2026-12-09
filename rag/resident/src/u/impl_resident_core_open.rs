use crate::a::model_id::ModelId;
use crate::a::pool_config::PoolConfig;
use crate::b::engine_error::EngineError;
use crate::e::model_registry::ModelRegistry;
use crate::h::queue_registrations::QueueRegistrations;
use crate::l::impl_cpu_subengine_new::a::cpu_deps::CpuDeps;
use crate::t::cpu_handle_factory::cpu_handle_factory;
use crate::t::cpu_subengine_name::CPU_SUBENGINE_NAME;
use crate::t::device_counters::DeviceCounters;
use crate::t::device_selection::DeviceSelection;
use crate::t::gpu_handle_factory::gpu_handle_factory;
use crate::t::gpu_ordinals::gpu_ordinals;
use crate::t::gpu_subengine_name::gpu_subengine_name;
use crate::t::index_names::index_names;
use crate::t::index_store::IndexStore;
use crate::t::resident_batch_probe::resident_batch_probe;
use crate::t::resident_config::ResidentConfig;
use crate::t::resident_cpu_setup::resident_cpu_setup;
use crate::t::resident_descriptor::resident_descriptor;
use crate::t::resident_engine_error::resident_engine_error;
use crate::t::resident_engine_types::ResidentEngineBuilder;
use crate::t::resident_engine_types::ResidentLateSink;
use crate::t::resident_error::ResidentError;
use crate::t::resident_gpu_setup::resident_gpu_setup;
use crate::t::resident_plan_error::resident_plan_error;
use crate::t::resident_resolver::ResidentResolver;
use crate::t::resident_values::ResidentValues;
use crate::t::write_plan_registry::WritePlanRegistry;
use crate::u::resident_core::ResidentCore;
use std::clone::Clone;
use std::option::Option::Some;
use std::result::Result;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::sync::Arc;
use std::vec::Vec;
impl ResidentCore {
    /// Opens the indexes and starts the engine on the selected devices. A GPU selection without a
    /// usable GPU fails with `ResidentError::Device`; there is no fallback to the CPU.
    pub(crate) fn open(cfg: &ResidentConfig) -> Result<ResidentCore, ResidentError> {
        let descriptor = resident_descriptor(&cfg.model_dir)?;
        let gpus = match cfg.devices {
            DeviceSelection::CpuOnly => Vec::new(),
            DeviceSelection::GpuOnly | DeviceSelection::Dual => gpu_ordinals()?,
        };
        let mut indexes = Vec::new();
        for name in index_names(&cfg.index_dir, &cfg.indexes)? {
            indexes
                .push(Arc::new(IndexStore::open(&cfg.index_dir, &name, &descriptor)?));
        }
        let counters = Arc::new(DeviceCounters::new());
        let plans = WritePlanRegistry::new();
        let late = ResidentLateSink::new();
        let cpu_encodes = cfg.devices != DeviceSelection::GpuOnly;
        let mut cpu = resident_cpu_setup(
            &descriptor,
            cpu_encodes,
            if cpu_encodes { indexes.clone() } else { Vec::new() },
            plans.clone(),
            Arc::clone(&counters),
        );
        if cfg.devices == DeviceSelection::Dual {
            cpu.token_budget = 1024;
        }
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
        builder = builder.handle_with(CPU_SUBENGINE_NAME, cpu_handle_factory(cpu, deps));
        for ordinal in gpus {
            let gpu = resident_gpu_setup(
                ordinal,
                &descriptor,
                indexes.clone(),
                plans.clone(),
                Arc::clone(&counters),
            );
            builder = builder
                .handle_with(gpu_subengine_name(ordinal), gpu_handle_factory(gpu));
        }
        if let Some(workers) = cfg.workers {
            let workers = workers.max(1);
            builder = builder
                .workers(PoolConfig {
                    min_workers: workers,
                    max_workers: Some(workers),
                });
        } else if cfg.devices == DeviceSelection::Dual {
            builder = builder.workers(PoolConfig::for_model_overlap(
                candle_core::utils::get_num_threads(),
            ));
        }
        let engine = builder
            .start()
            .map_err(|e| match e {
                EngineError::Subengine { name, reason } if name != CPU_SUBENGINE_NAME => {
                    ResidentError::Device(format!("{name}: {reason}"))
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
#[cfg(test)]
#[path = "test/impl_resident_core_open.rs"]
mod tests;
