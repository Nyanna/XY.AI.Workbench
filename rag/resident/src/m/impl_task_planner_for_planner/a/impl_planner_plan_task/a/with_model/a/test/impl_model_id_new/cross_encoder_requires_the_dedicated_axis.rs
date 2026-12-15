use crate::c::capability_set::CapabilitySet;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::b::scorer_choice::ScorerChoice;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::option::Option::None;
use std::string::ToString;
use crate::b::scorer_choice::ScorerChoice::CrossEncoder;

#[test]
fn cross_encoder_requires_the_dedicated_axis() {
    let caps = CapabilitySet::new().with("scoring", "minilm");
    let spec = similarity(CrossEncoder("minilm".to_string()), 4);
    assert!(expand(& spec, & models(), & caps, None).is_err());
}
