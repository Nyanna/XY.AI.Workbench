use crate::a::d_type::DType;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::a::pooling::Pooling;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::kinds_fn::kinds;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn embedding_full_chain_order_and_configs() {
    let ops = run_embedding(&embedding(EmbeddingMode::Query, Some("idx")), None);
    assert_eq!(
        kinds(& ops), vec![OperationKind::Tokenization, OperationKind::Embedding,
        OperationKind::Pooling, OperationKind::L2Normalization,
        OperationKind::IndexWrite,]
    );
    let tok = &ops[0];
    assert_eq!(tok.resource().kind(), ResourceKind::Tokenizer);
    assert_eq!(tok.resource().environment(), ExecutionEnvironment::CpuOnly);
    assert_eq!(tok.config().prefix.as_deref(), Some("query: "));
    assert_eq!(tok.config().max_seq_len, Some(512));
    let emb = &ops[1];
    assert_eq!(emb.resource().kind(), ResourceKind::Encoder);
    assert_eq!(emb.config().dtype, Some(DType::F16));
    assert_eq!(emb.descriptor().params().dimension(), Some(384));
    assert_eq!(ops[2].config().pooling, Some(Pooling::Mean));
    assert_eq!(ops[3].resource().kind(), ResourceKind::Encoder);
    let write = &ops[4];
    assert_eq!(write.resource().kind(), ResourceKind::Index);
    assert_eq!(write.resource().environment(), ExecutionEnvironment::Any);
    assert_eq!(write.resource().index(), Some(& IndexId::new("idx")));
}
