use crate::a::index_id::IndexId;
use crate::e::model_registry::ModelRegistry;
use crate::h::queue_registrations::QueueRegistrations;
use crate::l::impl_cpu_subengine_new::a::cpu_deps::CpuDeps;
use crate::l::late_sink::LateSink;
use crate::t::cpu_handle_factory::cpu_handle_factory;
use crate::t::cpu_setup::CpuSetup;
use crate::t::cpu_subengine_name::CPU_SUBENGINE_NAME;
use crate::t::device_counters::DeviceCounters;
use crate::t::index_store::IndexStore;
use crate::t::resident_batch_probe::resident_batch_probe;
use crate::t::resident_engine_types::ResidentEngine;
use crate::t::resident_engine_types::ResidentEngineBuilder;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::e5_model::e5_model;
use crate::t::resident_fixtures::e5_setup::e5_setup;
use crate::t::resident_fixtures::scratch_dir::scratch_dir;
use crate::t::resident_plan_error::resident_plan_error;
use crate::t::resident_resolver::ResidentResolver;
use crate::t::resident_values::ResidentValues;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::path::PathBuf;
use std::sync::Arc;
/// Started engine whose only sub-engine is the CPU handle, with the empty index `docs`.
pub(crate) fn cpu_engine(
    tag: &str,
) -> (ResidentEngine, Arc<IndexStore>, Arc<DeviceCounters>, PathBuf) {
    let dir = scratch_dir(tag);
    let descriptor = e5_descriptor();
    let store = Arc::new(IndexStore::open(&dir, "docs", &descriptor).unwrap());
    let counters = Arc::new(DeviceCounters::new());
    let plans = WritePlanRegistry::new();
    let late = LateSink::new();
    let setup = CpuSetup {
        cores: 2,
        lanes_per_core: 1,
        token_budget: 4096,
        tokenize_batch: 8,
        model: e5_model(),
        setup: e5_setup(),
        encode: true,
        indexes: vec![Arc::clone(& store)],
        plans: plans.clone(),
        counters: Arc::clone(&counters),
    };
    let deps = CpuDeps {
        models: Arc::new(ModelRegistry::with_builtin()),
        registrations: Arc::new(QueueRegistrations::new()),
    };
    let engine = ResidentEngineBuilder::new()
        .model(descriptor)
        .task_resolver(Arc::new(ResidentResolver::new()))
        .value_builder(
            Arc::new(ResidentValues {
                late: late.clone(),
                plans,
            }),
        )
        .plan_error(resident_plan_error())
        .batch_probe(resident_batch_probe())
        .index(IndexId("docs".into()), store.index())
        .handle_with(CPU_SUBENGINE_NAME, cpu_handle_factory(setup, deps))
        .start()
        .unwrap();
    assert!(late.bind(engine.sink()));
    (engine, store, counters, dir)
}
