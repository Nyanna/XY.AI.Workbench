use crate::c::capability_set::CapabilitySet;
use crate::a::embedding_mode::EmbeddingMode;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::model::MODEL;
use crate::c::model_descriptor::ModelDescriptor;
use crate::d::model_descriptors::ModelDescriptors;
use crate::h::planned_operation::PlannedOperation;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::option::Option::None;
use std::string::ToString;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::a::scoring::Scoring::Cosine;
use crate::b::scorer_choice::ScorerChoice::Vector;

#[test]
fn unknown_model_for_embedding_and_similarity() {
    let empty = ModelDescriptors::new();
    let err = expand(
            &embedding(Query, None),
            &empty,
            &CapabilitySet::new(),
            None,
        )
        .unwrap_err();
    assert_eq!(err, ExpandErrorExpander::UnknownModel { model : MODEL.to_string() });
    assert_eq!(err.to_string(), "unbekanntes Modell: e5");
    let err = expand(
            &similarity(Vector(Cosine), 3),
            &empty,
            &CapabilitySet::new(),
            None,
        )
        .unwrap_err();
    assert!(matches!(err, ExpandErrorExpander::UnknownModel { .. }));
}
