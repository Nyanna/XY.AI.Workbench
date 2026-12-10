use crate::b::batch_info::BatchInfo;
use crate::c::capability_set::CapabilitySet;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::k::planner_builder::PlannerBuilder;
use crate::a::planner_config_error::PlannerConfigError;
use crate::a::queue_kind::QueueKind;
use crate::a::resource_kind::ResourceKind;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::builder::builder;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::plan_err::plan_err;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::vector_spec::vector_spec;
use std::clone::Clone;
use std::option::Option::None;
use std::result::Result::Err;
use std::string::ToString;
use std::sync::Arc;

#[test]
fn failed_start_keeps_planner_stopped() {
    let log = new_logPlanner();
    let [cpu, gpu, shared] = trioPlanner(&log);
    let broken = Arc::new(
        MockEngine::new("broken", QueueKind::Gpu, &[], &log).failing_start("no device"),
    );
    let values = ChainBuilder::new(None);
    let planner = builder(&[cpu.clone(), broken, gpu.clone(), shared], &values).build();
    assert_eq!(
        planner.start(), Err(PlannerConfigError::StartFailed { subengine : "broken"
        .to_string(), reason : "no device".to_string(), })
    );
    assert!(! planner.is_started());
    assert_eq!(cpu.starts(), 1);
    assert_eq!(gpu.starts(), 0);
    assert_eq!(
        plan_err(planner.expand(& new_taskPlanner(vector_spec()))), PlanError::NotStarted
    );
    assert!(planner.capabilities().is_empty());
}
