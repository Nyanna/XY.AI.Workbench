use crate::c::capability_set::CapabilitySet;
use crate::a::device_kind::DeviceKind;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::idle_expander::idleExpander;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;

#[test]
fn similarity_ignores_idle_notification() {
    let spec = similarity(ScorerChoice::Vector(Scoring::Cosine), 3);
    let gpu = idleExpander(&[DeviceKind::Gpu]);
    let ops = expand(&spec, &models(), &CapabilitySet::new(), Some(&gpu)).unwrap();
    assert!(
        ops.iter().all(| o | o.resource().environment() == ExecutionEnvironment::Any)
    );
}
