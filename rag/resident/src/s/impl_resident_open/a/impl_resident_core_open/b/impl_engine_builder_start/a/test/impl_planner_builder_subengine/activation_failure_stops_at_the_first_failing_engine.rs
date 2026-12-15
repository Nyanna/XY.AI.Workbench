use crate::b::batch_info::BatchInfo;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::b::idle_notification::IdleNotification;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
use crate::a::task_state::TaskState;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::gpu_idle::gpu_idle;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::plan_err::plan_err;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use std::sync::Arc;
use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind::Encoder;
use crate::a::resource_kind::ResourceKind::Index;

#[test]
fn activation_failure_stops_at_the_first_failing_engine() {
    let log = new_logPlanner();
    let [cpu, gpu, _] = trioPlanner(&log);
    let shared = Arc::new(
        MockEngine::new(
                "shared",
                Shared,
                &[Encoder, Index],
                &log,
            )
            .failing_activate("boom"),
    );
    let values = ChainBuilder::new(None);
    let planner = startedPlanner(&[cpu.clone(), gpu.clone(), shared], &values);
    planner.set_idle(gpu_idle());
    let task = new_taskPlanner(embedding_specPlanner("m", Some("idx")));
    assert_eq!(
        plan_err(planner.expand(& task)), PlanError::Activation { subengine : "shared"
        .to_string(), reason : "boom".to_string() }
    );
    assert_eq!(task.state(), TaskState::Claimed);
    assert_eq!(cpu.activations(), 1);
    assert_eq!(gpu.activations(), 0);
    assert_eq!(values.built(), 0);
}
