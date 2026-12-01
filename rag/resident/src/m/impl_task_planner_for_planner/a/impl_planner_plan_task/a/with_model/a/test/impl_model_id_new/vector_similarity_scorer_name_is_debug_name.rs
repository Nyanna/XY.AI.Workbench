use crate::c::capability_set::CapabilitySet;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::operation_config::OperationConfig;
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
fn vector_similarity_scorer_name_is_debug_name() {
    for (scoring, name) in [
        (Scoring::Cosine, "Cosine"),
        (Scoring::DotProduct, "DotProduct"),
        (Scoring::NegEuclidean, "NegEuclidean"),
    ] {
        let ops = expand(
                &similarity(ScorerChoice::Vector(scoring), 3),
                &models(),
                &CapabilitySet::new(),
                None,
            )
            .unwrap();
        assert_eq!(ops[0].config().scorer.as_deref(), Some(name));
    }
}
