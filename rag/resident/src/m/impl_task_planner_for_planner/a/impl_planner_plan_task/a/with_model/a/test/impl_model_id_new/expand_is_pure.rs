use crate::c::capability_set::CapabilitySet;
use crate::a::device_kind::DeviceKind;
use crate::a::embedding_mode::EmbeddingMode;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::b::scorer_choice::ScorerChoice;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::cross_encoder_caps::cross_encoder_caps;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::idle_expander::idleExpander;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use crate::a::device_kind::DeviceKind::GpuKind;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::b::scorer_choice::ScorerChoice::CrossEncoder;

#[test]
fn expand_is_pure() {
    let spec = embedding(Query, Some("idx"));
    let gpu = idleExpander(&[GpuKind]);
    let a = run_embedding(&spec, Some(&gpu));
    let b = run_embedding(&spec, Some(&gpu));
    assert_eq!(a, b);
    let sim = similarity(CrossEncoder("minilm".to_string()), 9);
    let a = expand(&sim, &models(), &cross_encoder_caps(), None).unwrap();
    let b = expand(&sim, &models(), &cross_encoder_caps(), None).unwrap();
    assert_eq!(a, b);
}
