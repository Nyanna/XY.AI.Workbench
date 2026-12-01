use crate::c::capability_set::CapabilitySet;
use crate::a::d_type::DType;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
use crate::c::model_descriptor::ModelDescriptor;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::scope::Scope;
use crate::b::scorer_choice::ScorerChoice;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::cross_encoder_caps::cross_encoder_caps;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::kinds_fn::kinds;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use std::string::ToString;
use std::vec::Vec;

#[test]
fn cross_encoder_chain() {
    let spec = similarity(ScorerChoice::CrossEncoder("minilm".to_string()), 4);
    let ops = expand(&spec, &models(), &cross_encoder_caps(), None).unwrap();
    assert_eq!(
        kinds(& ops), vec![OperationKind::Tokenization, OperationKind::Inference,
        OperationKind::Similarity,]
    );
    let index = IndexId::new("42");
    let tok = &ops[0];
    assert_eq!(tok.resource().kind(), ResourceKind::Tokenizer);
    assert_eq!(tok.resource().environment(), ExecutionEnvironment::CpuOnly);
    assert_eq!(tok.resource().index(), Some(& index));
    assert_eq!(tok.config().max_seq_len, Some(512));
    assert_eq!(tok.config().scope, Some(Scope::Subtree { root : 7 }));
    let inf = &ops[1];
    assert_eq!(inf.resource().kind(), ResourceKind::CrossEncoder);
    assert_eq!(inf.resource().environment(), ExecutionEnvironment::Any);
    assert!(inf.resource().index().is_none());
    assert_eq!(inf.config().scorer.as_deref(), Some("minilm"));
    assert_eq!(inf.config().dtype, Some(DType::F16));
    let sim = &ops[2];
    assert_eq!(sim.resource().kind(), ResourceKind::CrossEncoder);
    assert_eq!(sim.resource().index(), Some(& index));
    assert_eq!(sim.config().scorer.as_deref(), Some("minilm"));
    assert_eq!(sim.config().scope, Some(Scope::Subtree { root : 7 }));
    assert_eq!(sim.descriptor().params().top_k(), Some(4));
    let kinds: Vec<_> = ops.iter().map(|o| o.resource().kind()).collect();
    assert_eq!(
        kinds, [ResourceKind::Tokenizer, ResourceKind::CrossEncoder,
        ResourceKind::CrossEncoder]
    );
    assert!(ops.iter().all(| o | o.descriptor().params().mode().is_none()));
}
