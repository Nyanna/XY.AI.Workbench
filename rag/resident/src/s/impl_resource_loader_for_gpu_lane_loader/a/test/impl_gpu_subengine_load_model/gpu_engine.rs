use crate::b::batch_info::BatchInfo;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_subengine_name::CPU_SUBENGINE_NAME;
use crate::g::chain_input::ChainInput;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::cpu_deps::CpuDeps;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::cpu_setup::CpuSetup;
use crate::a::d_type::DType;
use crate::b::device_counters::DeviceCounters;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::n::engine_wiring::EngineWiring;
use crate::e::gpu_config::GpuConfig;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::gpu_setup::GpuSetup;
use crate::a::index_id::IndexId;
use crate::g::index_store::IndexStore;
use crate::l::late_sink::LateSink;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::e::model_registry::ModelRegistry;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::model_setup::ModelSetup;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::c::precision_profile::PrecisionProfile;
use crate::h::queue_registrations::QueueRegistrations;
use crate::p::resident_core::a::resident_engine::ResidentEngine;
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
use crate::s::impl_resident_open::a::impl_resident_core_open::c::cpu_handle_factory::cpu_handle_factory::cpu_handle_factory;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_model::e5_model;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_setup::e5_setup;
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::gpu_handle_factory::gpu_handle_factory;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::gpu_subengine_name::gpu_subengine_name;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_batch_probe::resident_batch_probe;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_gpu_config::resident_gpu_config;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_plan_error::resident_plan_error;
#[cfg(test)]
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::scratch_dir_scratch_dir::scratch_dirScratchDir;
use std::clone::Clone;
use std::convert::Into;
use std::path::PathBuf;
use std::sync::Arc;
use std::vec::Vec;

/// Started engine with the GPU handle of device 0 and a CPU handle that only tokenizes, with the
/// empty index `docs` on the GPU.
pub(crate) fn gpu_engine(
    tag: &str,
) -> (ResidentEngine, Arc<IndexStore>, Arc<DeviceCounters>, PathBuf) {
    let dir = scratch_dirScratchDir(tag);
    let descriptor = e5_descriptor();
    let store = Arc::new(IndexStore::open(&dir, "docs", &descriptor).unwrap());
    let counters = Arc::new(DeviceCounters::new());
    let plans = WritePlanRegistry::new();
    let late = LateSink::new();
    let cpu = CpuSetup {
        token_budget: 4096,
        tokenize_batch: 8,
        model: e5_model(),
        setup: e5_setup(),
        encode: false,
        indexes: Vec::new(),
        plans: plans.clone(),
        counters: Arc::clone(&counters),
    };
    let deps = CpuDeps {
        models: Arc::new(ModelRegistry::with_builtin()),
        registrations: Arc::new(QueueRegistrations::new()),
    };
    let gpu = GpuSetup {
        ordinal: 0,
        gpu: resident_gpu_config(8 << 20, 8 << 20),
        work_dir: dir.join("nvcc"),
        token_budget: 4096,
        model: e5_model(),
        descriptor: Arc::new(descriptor.clone()),
        encoder_dtypes: Vec::new(),
        segment_rows: 64,
        indexes: vec![Arc::clone(& store)],
        plans: plans.clone(),
        counters: Arc::clone(&counters),
        profiles: Vec::new(),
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
        .handle_with(CPU_SUBENGINE_NAME, cpu_handle_factory(cpu, deps))
        .handle_with(gpu_subengine_name(0), gpu_handle_factory(gpu))
        .start()
        .unwrap_or_else(|e| {
            panic!("the engine with the GPU handle did not start: {e:?}")
        });
    assert!(late.bind(engine.sink()));
    (engine, store, counters, dir)
}
