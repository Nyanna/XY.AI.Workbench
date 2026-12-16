use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::task_fn::task;
use std::string::ToString;

#[test]
fn backend_count_mismatch() {
    let mut b = MockBackendEmbedding::new();
    b.wrong_count = true;
    let e = task(vec!["a".to_string(), "b".to_string()]).run(&b).unwrap_err();
    assert_eq!(e, EmbeddingError::CountMismatch { expected : 2, got : 1 });
}
