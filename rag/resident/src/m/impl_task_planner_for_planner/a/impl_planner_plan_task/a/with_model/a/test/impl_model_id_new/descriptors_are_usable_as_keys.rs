use crate::a::embedding_mode::EmbeddingMode;
use crate::b::idle_notification::IdleNotification;
use crate::g::operation_descriptor::OperationDescriptor;
use crate::h::planned_operation::PlannedOperation;
use crate::g::task_spec::TaskSpec;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::embedding::embedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::run_embedding::run_embedding;
use std::clone::Clone;
use std::collections::HashSet;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn descriptors_are_usable_as_keys() {
    use std::collections::HashSet;
    let ops = run_embedding(&embedding(EmbeddingMode::Query, Some("idx")), None);
    let set: HashSet<_> = ops.iter().map(|o| o.descriptor().clone()).collect();
    assert_eq!(set.len(), ops.len());
}
