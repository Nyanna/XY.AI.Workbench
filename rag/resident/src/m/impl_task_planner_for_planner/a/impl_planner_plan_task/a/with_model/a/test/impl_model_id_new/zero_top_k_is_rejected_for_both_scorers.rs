use crate::c::capability_set::CapabilitySet;
use crate::a::config_error::ConfigError;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::cross_encoder_caps::cross_encoder_caps;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::option::Option::None;
use std::string::ToString;

#[test]
fn zero_top_k_is_rejected_for_both_scorers() {
    let vector = similarity(ScorerChoice::Vector(Scoring::Cosine), 0);
    let cross = similarity(ScorerChoice::CrossEncoder("minilm".to_string()), 0);
    for spec in [vector, cross] {
        let err = expand(&spec, &models(), &cross_encoder_caps(), None).unwrap_err();
        assert_eq!(err, ExpandErrorExpander::Config(ConfigError::ZeroTopK));
        assert_eq!(
            err.to_string(), "Konfigurationsfehler: top_k muss größer als 0 sein"
        );
    }
}
