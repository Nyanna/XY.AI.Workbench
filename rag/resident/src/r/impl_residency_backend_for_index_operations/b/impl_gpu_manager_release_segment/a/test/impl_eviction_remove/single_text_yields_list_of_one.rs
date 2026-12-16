use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::task_fn::task;

#[test]
fn single_text_yields_list_of_one() {
    let b = MockBackendEmbedding::new();
    let r = task("abc").run(&b).unwrap();
    assert_eq!(r.as_embeddings().unwrap(), & [vec![3.0, 1.0]]);
}
