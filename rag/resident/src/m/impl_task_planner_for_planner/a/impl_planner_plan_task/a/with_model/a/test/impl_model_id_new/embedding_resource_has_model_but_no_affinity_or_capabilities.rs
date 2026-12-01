use crate::c::affinity::Affinity;
use crate::c::capability_set::CapabilitySet;
use crate::a::embedding_mode::EmbeddingMode;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::model::MODEL;
use crate::a::model_id::ModelId;
use crate::h::planned_operation::PlannedOperation;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn embedding_resource_has_model_but_no_affinity_or_capabilities() {
    let ops = run_embedding(&embedding(EmbeddingMode::Query, None), None);
    for op in &ops {
        assert_eq!(op.resource().model(), Some(& ModelId::new(MODEL)));
        assert!(op.resource().affinity().is_none());
        assert!(op.resource().capabilities().is_empty());
        assert!(op.resource().index().is_none());
    }
}
