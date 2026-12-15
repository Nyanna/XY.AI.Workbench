use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::task_fn::task;

#[test]
fn empty_string_is_passed_to_backend() {
    let b = MockBackendEmbedding::new();
    let r = task("").run(&b).unwrap();
    assert_eq!(r.as_embeddings().unwrap(), & [vec![0.0, 1.0]]);
}
