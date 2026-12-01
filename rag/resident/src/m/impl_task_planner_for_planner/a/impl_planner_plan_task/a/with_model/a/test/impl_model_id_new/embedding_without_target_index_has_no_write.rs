use crate::a::embedding_mode::EmbeddingMode;
use crate::b::idle_notification::IdleNotification;
use crate::a::operation_kind::OperationKind;
use crate::h::planned_operation::PlannedOperation;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::kinds_fn::kinds;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use std::option::Option::None;

#[test]
fn embedding_without_target_index_has_no_write() {
    let ops = run_embedding(&embedding(EmbeddingMode::Query, None), None);
    assert!(! kinds(& ops).contains(& OperationKind::IndexWrite));
    assert_eq!(ops.len(), 4);
}
