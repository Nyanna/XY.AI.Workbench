use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::task_fn::task;
use std::ops::Index;
use std::string::ToString;
use std::sync::atomic::Ordering;

#[test]
fn many_preserves_order_and_duplicates() {
    let b = MockBackendEmbedding::new();
    let t = task(vec!["a".to_string(), "bbb".to_string(), "a".to_string()]);
    let r = t.run(&b).unwrap();
    let v = r.as_embeddings().unwrap();
    assert_eq!(v.len(), 3);
    assert_eq!(v[0], v[2]);
    assert_eq!(v[1] [0], 3.0);
    assert_eq!(b.calls.load(Ordering::SeqCst), 1);
}
