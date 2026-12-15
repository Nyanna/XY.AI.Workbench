use crate::c::capability_set::CapabilitySet;
use crate::a::d_type::DTypeD;
use crate::a::embedding_mode::EmbeddingMode;
use crate::a::execution_environment::ExecutionEnvironment;
use crate::b::expand_error_expander::ExpandErrorExpander;
use crate::b::idle_notification::IdleNotification;
use crate::a::index_id::IndexId;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::model::MODEL;
use crate::c::model_descriptor::ModelDescriptor;
use crate::a::model_id::ModelId;
use crate::e::operation_config::OperationConfig;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::a::resource_kind::ResourceKind;
use crate::e::resource_requirements::ResourceRequirements;
use crate::d::scope::Scope;
use crate::b::scorer_choice::ScorerChoice;
use crate::a::scoring::Scoring;
use crate::g::task_spec::TaskSpec;
use crate::j::impl_expander_for_standard_expander::a::expand::expand::expand;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::kinds_fn::kinds;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::models::models;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::similarity::similarity;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::scoring::Scoring::DotProduct;
use crate::b::scorer_choice::ScorerChoice::Vector;

#[test]
fn vector_similarity_chain() {
    let spec = similarity(Vector(DotProduct), 5);
    let ops = expand(&spec, &models(), &CapabilitySet::new(), None).unwrap();
    assert_eq!(kinds(& ops), vec![OperationKind::Similarity, OperationKind::TopK]);
    let index = IndexId::new("42");
    let model = ModelId::new(MODEL);
    let sim = &ops[0];
    assert_eq!(sim.resource().kind(), ResourceKind::Scorer);
    assert_eq!(sim.resource().environment(), ExecutionEnvironment::Any);
    assert_eq!(sim.resource().model(), Some(& model));
    assert_eq!(sim.resource().index(), Some(& index));
    assert_eq!(sim.config().scorer.as_deref(), Some("DotProduct"));
    assert_eq!(sim.config().scope, Some(Scope::Subtree { root : 7 }));
    assert_eq!(sim.config().dtype, Some(DTypeD::F16));
    assert_eq!(sim.descriptor().params().dimension(), Some(384));
    assert_eq!(sim.descriptor().params().top_k(), None);
    let top = &ops[1];
    assert_eq!(top.resource().kind(), ResourceKind::Scorer);
    assert_eq!(top.resource().index(), Some(& index));
    assert_eq!(top.descriptor().params().top_k(), Some(5));
    assert_eq!(top.descriptor().params().dimension(), None);
    for op in &ops {
        assert_eq!(op.resource().model(), Some(& model));
        assert_eq!(op.descriptor().params().mode(), None);
    }
}
