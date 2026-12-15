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
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::scoring::Scoring::Cosine;
use crate::a::scoring::Scoring::DotProduct;
use crate::a::scoring::Scoring::NegEuclidean;
use crate::b::scorer_choice::ScorerChoice::Vector;

#[test]
fn vector_similarity_scorer_name_is_debug_name() {
    for (scoring, name) in [
        (Cosine, "Cosine"),
        (DotProduct, "DotProduct"),
        (NegEuclidean, "NegEuclidean"),
    ] {
        let ops = expand(
                &similarity(Vector(scoring), 3),
                &models(),
                &CapabilitySet::new(),
                None,
            )
            .unwrap();
        assert_eq!(ops[0].config().scorer.as_deref(), Some(name));
    }
}
