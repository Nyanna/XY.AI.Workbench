use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
use crate::r::gpu_handle_factory_with_scoring::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::task_fn::task;

#[test]
fn empty_string_is_passed_to_backend() {
    let b = MockBackendEmbedding::new();
    let r = task("").run(&b).unwrap();
    assert_eq!(r.as_embeddings().unwrap(), & [vec![0.0, 1.0]]);
}
