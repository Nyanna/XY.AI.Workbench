use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::task_fn::task;
use std::string::ToString;

#[test]
fn backend_count_mismatch() {
    let mut b = MockBackendEmbedding::new();
    b.wrong_count = true;
    let e = task(vec!["a".to_string(), "b".to_string()]).run(&b).unwrap_err();
    assert_eq!(e, EmbeddingError::CountMismatch { expected : 2, got : 1 });
}
