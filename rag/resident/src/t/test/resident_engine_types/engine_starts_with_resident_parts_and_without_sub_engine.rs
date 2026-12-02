use crate::a::operation_kind::OperationKind;
use crate::a::resource_kind::ResourceKind;
use crate::a::task_params::TaskParams;
use crate::a::task_state::TaskState;
use crate::c::plan_error::PlanError;
use crate::a::task_error::TaskError;
use crate::l::late_sink::LateSink;
use crate::t::resident_batch_probe::resident_batch_probe;
use crate::t::resident_engine_types::ResidentEngineBuilder;
use crate::t::resident_fixtures::e5_descriptor::e5_descriptor;
use crate::t::resident_fixtures::embed_task::embed_task;
use crate::t::resident_fixtures::write_request::write_request;
use crate::t::resident_plan_error::resident_plan_error;
use crate::t::resident_resolver::ResidentResolver;
use crate::t::resident_task_error::ResidentTaskError;
use crate::t::resident_values::ResidentValues;
use crate::t::write_plan_registry::WritePlanRegistry;
use std::sync::Arc;
use std::thread;
use std::time::Duration;
use std::time::Instant;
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
    while task.state() != TaskState::Completed && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(5));
    }
    let expected = PlanError::MissingPlanningCapability {
        kind: OperationKind::Tokenization,
        resource: ResourceKind::Tokenizer,
    };
    let Some(Err(TaskError::Failed(error))) = task.result() else {
        panic!("task must fail with a plan error, state {:?}", task.state());
    };
    assert_eq!(error, & ResidentTaskError::Plan(expected.to_string()));
    assert_eq!(plans.len(), 0);
    assert!(engine.shutdown().is_ok());
}
