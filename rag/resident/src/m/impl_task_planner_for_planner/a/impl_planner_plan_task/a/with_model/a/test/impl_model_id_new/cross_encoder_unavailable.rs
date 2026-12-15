use crate::c::capability_set::CapabilitySet;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::b::scorer_choice::ScorerChoice;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::cross_encoder_caps::cross_encoder_caps;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::option::Option::None;
use std::string::ToString;
use crate::b::scorer_choice::ScorerChoice::CrossEncoder;

#[test]
fn cross_encoder_unavailable() {
    let spec = similarity(CrossEncoder("other".to_string()), 4);
    let err = expand(&spec, &models(), &cross_encoder_caps(), None).unwrap_err();
    assert_eq!(err, ExpandErrorExpander::ScoringUnavailable { scorer : "other".to_string() });
    assert_eq!(err.to_string(), "Scoring-Verfahren nicht verfügbar: other");
    let err = expand(&spec, &models(), &CapabilitySet::new(), None).unwrap_err();
    assert!(matches!(err, ExpandErrorExpander::ScoringUnavailable { .. }));
}
