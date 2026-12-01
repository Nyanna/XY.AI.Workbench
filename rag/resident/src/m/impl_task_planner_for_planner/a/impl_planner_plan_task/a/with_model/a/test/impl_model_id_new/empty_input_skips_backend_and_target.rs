use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_backend_embedding::MockBackendEmbedding;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_target::MockTarget;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::task_fn::task;
use std::clone::Clone;
use std::default::Default;
use std::string::String;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::vec::Vec;

#[test]
fn empty_input_skips_backend_and_target() {
    let b = MockBackendEmbedding::new();
    let r = task(Vec::<String>::new()).run(&b).unwrap();
    assert_eq!(r.as_embeddings().unwrap().len(), 0);
    let tg = Arc::new(MockTarget::default());
    let r = task(Vec::<String>::new()).with_target(tg.clone()).run(&b).unwrap();
    assert_eq!(r.as_entry_refs().unwrap().len(), 0);
    assert_eq!(b.calls.load(Ordering::SeqCst), 0);
    assert_eq!(tg.calls.load(Ordering::SeqCst), 0);
}
