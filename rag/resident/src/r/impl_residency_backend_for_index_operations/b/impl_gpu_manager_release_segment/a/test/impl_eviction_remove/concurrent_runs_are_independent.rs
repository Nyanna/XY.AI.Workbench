use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::task_fn::task;
use std::ops::Index;
use std::sync::atomic::Ordering;
use std::thread::scope;

#[test]
fn concurrent_runs_are_independent() {
    let b = MockBackendEmbedding::new();
    let t = task("abcd");
    scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let r = t.run(&b).unwrap();
                assert_eq!(r.as_embeddings().unwrap() [0] [0], 4.0);
            });
        }
    });
    assert_eq!(b.calls.load(Ordering::SeqCst), 4);
}
