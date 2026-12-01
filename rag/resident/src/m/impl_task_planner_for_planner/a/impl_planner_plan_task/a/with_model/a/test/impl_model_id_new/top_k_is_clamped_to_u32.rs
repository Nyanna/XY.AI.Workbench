use crate::c::capability_set::CapabilitySet;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn top_k_is_clamped_to_u32() {
    let spec = similarity(ScorerChoice::Vector(Scoring::Cosine), usize::MAX);
    let ops = expand(&spec, &models(), &CapabilitySet::new(), None).unwrap();
    assert_eq!(ops[1].descriptor().params().top_k(), Some(u32::MAX as usize));
}
