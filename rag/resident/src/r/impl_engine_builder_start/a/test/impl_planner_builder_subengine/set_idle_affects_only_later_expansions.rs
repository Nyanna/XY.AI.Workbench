use crate::b::batch_info::BatchInfo;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::b::idle_notification::IdleNotification;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::a::queue_kind::QueueKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::cpu_idle::cpu_idle;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::embedding_spec_planner::embedding_specPlanner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::flags::flags;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::gpu_idle::gpu_idle;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::one::one;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::queues_fn::queues;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
#[cfg(test)]
use crate::r::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use std::option::Option::None;

#[test]
fn set_idle_affects_only_later_expansions() {
    let log = new_logPlanner();
    let values = ChainBuilder::new(None);
    let planner = startedPlanner(&trioPlanner(&log), &values);
    planner.set_idle(cpu_idle());
    let first = one(planner.expand(&new_taskPlanner(embedding_specPlanner("m", None))));
    planner.set_idle(gpu_idle());
    let second = one(planner.expand(&new_taskPlanner(embedding_specPlanner("m", None))));
    use QueueKind::*;
    assert_eq!(queues(& first), [Cpu, Cpu, Cpu, Cpu]);
    assert_eq!(queues(& second), [Cpu, Gpu, Gpu, Gpu]);
    assert_eq!(flags(& first), [true; 4]);
}
