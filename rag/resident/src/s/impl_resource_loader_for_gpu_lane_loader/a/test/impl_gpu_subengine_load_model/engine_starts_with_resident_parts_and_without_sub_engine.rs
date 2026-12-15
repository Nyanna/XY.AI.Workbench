use crate::b::batch_info::BatchInfo;
use crate::g::chain_input::ChainInput;
use crate::o::engine::Engine;
use crate::q::engine_builder::EngineBuilder;
use crate::b::engine_error::EngineError;
use crate::l::engine_step::EngineStep;
use crate::b::index_write_request::IndexWriteRequest;
use crate::l::late_sink::LateSink;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_engine_builder::ResidentEngineBuilder;
use crate::a::resident_resolver::ResidentResolver;
use crate::c::resident_task::ResidentTask;
use crate::b::resident_task_error::ResidentTaskError;
use crate::m::resident_values::ResidentValues;
use crate::a::resource_kind::ResourceKind;
use crate::a::shutdown_report::ShutdownReport;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::a::task_error::TaskError;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::i::write_plan_registry::WritePlanRegistry;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::e5_descriptor::e5_descriptor;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::embed_task::embed_task;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_batch_probe::resident_batch_probe;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::resident_plan_error::resident_plan_error;
use crate::s::impl_resource_loader_for_gpu_lane_loader::a::impl_gpu_subengine_load_model::tests::write_request::write_request;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::cmp::PartialOrd;
use std::default::Default;
use std::ops::Add;
use std::option::Option::Some;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::time::Instant;
use crate::a::operation_kind::OperationKind::Tokenization;
use crate::a::resource_kind::ResourceKind::Tokenizer;
use crate::a::task_error::TaskError::Failed;
use crate::a::task_state::TaskState::Completed;
use crate::c::plan_error::PlanError::MissingPlanningCapability;
use std::thread::sleep;

/// Without a sub-engine the engine starts, but nothing can plan the first step: the task fails
/// with a plan error before any chain is built, so no write plan is registered.
#[test]
fn engine_starts_with_resident_parts_and_without_sub_engine() {
    let late = LateSink::new();
    let plans = WritePlanRegistry::new();
    let engine = ResidentEngineBuilder::new()
        .model(e5_descriptor())
        .task_resolver(Arc::new(ResidentResolver::new()))
        .value_builder(
            Arc::new(ResidentValues {
                late: late.clone(),
                plans: plans.clone(),
            }),
        )
        .plan_error(resident_plan_error())
        .batch_probe(resident_batch_probe())
        .start()
        .unwrap();
    assert!(late.bind(engine.sink()));
    let task = engine
        .enqueue(embed_task(&["a"], Some(write_request(1))), TaskParams::default())
        .unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while task.state() != Completed && Instant::now() < deadline {
        sleep(Duration::from_millis(5));
    }
    let expected = MissingPlanningCapability {
        kind: Tokenization,
        resource: Tokenizer,
    };
    let Some(Err(Failed(error))) = task.result() else {
        panic!("task must fail with a plan error, state {:?}", task.state());
    };
    assert_eq!(error, & ResidentTaskError::Plan(expected.to_string()));
    assert_eq!(plans.len(), 0);
    assert!(engine.shutdown().is_ok());
}
