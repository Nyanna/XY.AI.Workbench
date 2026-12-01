use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::m::impl_task_planner_for_planner::a::impl_planner_plan_task::a::with_model::a::impl_model_id_new::tests::task_fn::task;
use std::ops::Index;
use std::sync::atomic::Ordering;

#[test]
fn concurrent_runs_are_independent() {
    let b = MockBackendEmbedding::new();
    let t = task("abcd");
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let r = t.run(&b).unwrap();
                assert_eq!(r.as_embeddings().unwrap() [0] [0], 4.0);
            });
        }
    });
    assert_eq!(b.calls.load(Ordering::SeqCst), 4);
}
