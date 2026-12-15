use crate::b::batch_info::BatchInfo;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::a::queue_kind::QueueKind::Cpu;
use crate::a::queue_kind::QueueKind::Gpu;
use crate::a::queue_kind::QueueKind::Shared;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::one::one;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::queues_fn::queues;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;
use crate::a::resource_kind::ResourceKind::Index;

#[test]
fn gpu_is_preferred_over_cpu_when_no_shared_engine_offers_the_kind() {
    let log = new_logPlanner();
    let [cpu, gpu, _] = trioPlanner(&log);
    let shared = Arc::new(
        MockEngine::new("shared", Shared, &[Index], &log),
    );
    let values = ChainBuilder::new(None);
    let planner = startedPlanner(&[cpu, gpu, shared], &values);
    let op = one(planner.expand(&new_taskPlanner(embedding_specPlanner("m", Some("idx")))));
    assert_eq!(queues(& op), [Cpu, Gpu, Gpu, Gpu, Shared]);
}
