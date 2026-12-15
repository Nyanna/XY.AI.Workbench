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
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::idle_expander::idleExpander;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::Some;
use crate::a::device_kind::DeviceKind::GpuKind;
use crate::a::scoring::Scoring::Cosine;
use crate::b::scorer_choice::ScorerChoice::Vector;

#[test]
fn similarity_ignores_idle_notification() {
    let spec = similarity(Vector(Cosine), 3);
    let gpu = idleExpander(&[GpuKind]);
    let ops = expand(&spec, &models(), &CapabilitySet::new(), Some(&gpu)).unwrap();
    assert!(
        ops.iter().all(| o | o.resource().environment() == ExecutionEnvironment::Any)
    );
}
