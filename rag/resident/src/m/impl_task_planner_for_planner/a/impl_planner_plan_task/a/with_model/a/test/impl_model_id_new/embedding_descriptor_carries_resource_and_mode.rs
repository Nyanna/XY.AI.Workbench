use crate::a::embedding_mode::EmbeddingMode;
use crate::b::idle_notification::IdleNotification;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::model::MODEL;
use crate::a::model_id::ModelId;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn embedding_descriptor_carries_resource_and_mode() {
    let ops = run_embedding(&embedding(EmbeddingMode::Passage, Some("idx")), None);
    let kinds: Vec<_> = ops.iter().map(|o| o.resource().kind()).collect();
    assert_eq!(
        kinds, [ResourceKind::Tokenizer, ResourceKind::Encoder, ResourceKind::Encoder,
        ResourceKind::Encoder, ResourceKind::Index,]
    );
    for op in &ops {
        let params = op.descriptor().params();
        assert_eq!(op.resource(), params.requirements());
        assert_eq!(op.resource().model().map(ModelId::as_str), Some(MODEL));
        assert_eq!(params.mode(), Some(EmbeddingMode::Passage));
        assert_eq!(params.top_k(), None);
    }
    assert_eq!(ops[0].config().prefix.as_deref(), Some("passage: "));
}
