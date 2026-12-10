use crate::g::chain_input::ChainInput;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::test_planner_planner::TestPlannerPlanner;
use std::marker::Send;
use std::marker::Sync;

#[test]
fn planner_types_are_thread_safe() {
    fn check<T: Send + Sync>() {}
    fn check_error<T: Send + Sync + std::error::Error>() {}
    check_error::<PlanError>();
    check::<TestPlannerPlanner>();
}
