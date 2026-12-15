use crate::a::embedding_mode::EmbeddingMode;
use crate::b::idle_notification::IdleNotification;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::f::operation_params::OperationParams;
use crate::h::planned_operation::PlannedOperation;
use crate::g::task_spec::TaskSpec;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use crate::a::embedding_mode::EmbeddingMode::Query;

#[test]
fn embedding_mode_query_in_descriptor() {
    let ops = run_embedding(&embedding(Query, None), None);
    assert!(
        ops.iter().all(| o | o.descriptor().params().mode() ==
        Some(EmbeddingMode::Query))
    );
}
