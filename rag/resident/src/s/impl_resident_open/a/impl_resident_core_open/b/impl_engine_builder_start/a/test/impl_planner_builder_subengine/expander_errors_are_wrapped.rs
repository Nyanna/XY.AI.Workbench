use crate::b::batch_info::BatchInfo;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::chain_builder::ChainBuilder;
use crate::g::chain_input::ChainInput;
use crate::a::config_error::ConfigError;
use crate::b::expand_error_expander::ExpandErrorExpander;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::mock_engine::MockEngine;
use crate::h::op_meta::OpMeta;
use crate::c::plan_error::PlanError;
use crate::b::planned_op::PlannedOp;
use crate::h::planned_operation::PlannedOperation;
use crate::k::planner::Planner;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::f::step_output::StepOutput;
use crate::i::step_payload::StepPayload;
use crate::f::task::Task;
use crate::g::task_planner::TaskPlanner;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::count_fn::count;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_log_planner::new_logPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::new_task_planner::new_taskPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::plan_err::plan_err;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::similarity_spec_planner::similarity_specPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::started_planner::startedPlanner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_engine_builder_start::a::impl_planner_builder_subengine::tests::trio_planner::trioPlanner;
use std::option::Option::None;
use std::string::ToString;

#[test]
fn expander_errors_are_wrapped() {
    let log = new_logPlanner();
    let values = ChainBuilder::new(None);
    let planner = startedPlanner(&trioPlanner(&log), &values);
    let zero = new_taskPlanner(similarity_specPlanner(ScorerChoice::Vector(Scoring::Cosine), 0));
    assert_eq!(
        plan_err(planner.expand(& zero)),
        PlanError::Expand(ExpandErrorExpander::Config(ConfigError::ZeroTopK))
    );
    let cross = new_taskPlanner(
        similarity_specPlanner(ScorerChoice::CrossEncoder("minilm".to_string()), 3),
    );
    assert_eq!(
        plan_err(planner.expand(& cross)),
        PlanError::Expand(ExpandErrorExpander::ScoringUnavailable { scorer : "minilm"
        .to_string() })
    );
    assert_eq!(count(& log, "activate"), 0);
}
