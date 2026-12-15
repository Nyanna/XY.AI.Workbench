use crate::c::capability_set::CapabilitySet;
use crate::a::d_type::DTypeD;
use crate::a::embedding_mode::EmbeddingMode;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::normalization::Normalization;
use crate::e::operation_config::OperationConfig;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use crate::a::pooling::Pooling;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::descriptor_expander::descriptorExpander;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::kinds_fn::kinds;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models_with::models_with;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::a::pooling::Pooling::Cls;

#[test]
fn descriptor_values_reach_operation_configs() {
    let mut d = descriptorExpander();
    d.pooling = Cls;
    d.normalization = Normalization::None;
    d.storage_dtype = DTypeD::F32;
    let ops = expand(
            &embedding(Passage, None),
            &models_with(d),
            &CapabilitySet::new(),
            None,
        )
        .unwrap();
    assert_eq!(
        kinds(& ops), vec![OperationKind::Tokenization, OperationKind::Embedding,
        OperationKind::Pooling,]
    );
    assert_eq!(ops[0].config().prefix.as_deref(), Some("passage: "));
    assert_eq!(ops[1].config().dtype, Some(DTypeD::F32));
    assert_eq!(ops[2].config().pooling, Some(Pooling::Cls));
}
