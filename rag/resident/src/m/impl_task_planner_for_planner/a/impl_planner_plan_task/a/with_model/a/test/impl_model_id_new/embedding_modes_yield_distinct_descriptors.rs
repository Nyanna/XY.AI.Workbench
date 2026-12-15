use crate::a::embedding_mode::EmbeddingMode;
use crate::b::idle_notification::IdleNotification;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::kinds_fn::kinds;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::embedding_mode::EmbeddingMode::Passage;
use crate::a::embedding_mode::EmbeddingMode::Query;

#[test]
fn embedding_modes_yield_distinct_descriptors() {
    let query = run_embedding(&embedding(Query, Some("idx")), None);
    let passage = run_embedding(&embedding(Passage, Some("idx")), None);
    assert_eq!(kinds(& query), kinds(& passage));
    for (q, p) in query.iter().zip(&passage) {
        assert_ne!(q.descriptor(), p.descriptor());
    }
}
