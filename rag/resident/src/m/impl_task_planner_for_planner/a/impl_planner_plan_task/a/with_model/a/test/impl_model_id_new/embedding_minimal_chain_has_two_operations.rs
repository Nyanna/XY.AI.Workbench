use crate::c::capability_set::CapabilitySet;
use crate::a::embedding_mode::EmbeddingMode;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::normalization::Normalization;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use crate::a::pooling::Pooling;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::descriptor_expander::descriptorExpander;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::kinds_fn::kinds;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models_with::models_with;
use std::option::Option::None;
use crate::a::embedding_mode::EmbeddingMode::Query;
use crate::a::pooling::Pooling::PerToken;

#[test]
fn embedding_minimal_chain_has_two_operations() {
    let mut cfg = descriptorExpander();
    cfg.pooling = PerToken;
    cfg.normalization = Normalization::None;
    let ops = expand(
            &embedding(Query, None),
            &models_with(cfg),
            &CapabilitySet::new(),
            None,
        )
        .unwrap();
    assert_eq!(
        kinds(& ops), vec![OperationKind::Tokenization, OperationKind::Embedding]
    );
}
