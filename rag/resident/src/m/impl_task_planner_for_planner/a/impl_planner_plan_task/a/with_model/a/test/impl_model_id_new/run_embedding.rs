use crate::c::capability_set::CapabilitySet;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use std::option::Option;
use std::vec::Vec;

pub(crate) fn run_embedding(
    spec: &TaskSpec,
    idle: Option<&IdleNotification>,
) -> Vec<PlannedOperation> {
    expand(spec, &models(), &CapabilitySet::new(), idle).unwrap()
}
