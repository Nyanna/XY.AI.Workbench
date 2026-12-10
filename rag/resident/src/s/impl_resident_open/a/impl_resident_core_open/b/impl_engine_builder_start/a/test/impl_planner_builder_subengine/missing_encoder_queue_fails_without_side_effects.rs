use crate::b::batch_info::BatchInfo;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::b::idle_notification::IdleNotification;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::a::operation_kind::OperationKind;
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
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::count_fn::count;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::gpu_idle::gpu_idle;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::plan_err::plan_err;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
use std::option::Option::None;
use std::sync::Arc;

#[test]
fn missing_encoder_queue_fails_without_side_effects() {
    let log = new_logPlanner();
    let cpu = Arc::new(
        MockEngine::new("cpu", QueueKind::Cpu, &[ResourceKind::Tokenizer], &log),
    );
    let values = ChainBuilder::new(None);
    let planner = startedPlanner(&[cpu], &values);
    planner.set_idle(gpu_idle());
    let task = new_taskPlanner(embedding_specPlanner("m", None));
    assert_eq!(
        plan_err(planner.expand(& task)), PlanError::MissingPlanningCapability { kind :
        OperationKind::Embedding, resource : ResourceKind::Encoder, }
    );
    assert_eq!(task.state(), TaskState::Claimed);
    assert_eq!(count(& log, "announce"), 0);
    assert_eq!(count(& log, "activate"), 0);
    assert_eq!(values.built(), 0);
}
