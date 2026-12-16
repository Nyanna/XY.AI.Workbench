use crate::a::backend_error_embedding::BackendErrorEmbedding;
use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_target::MockTarget;
use crate::c::task_result::TaskResult;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::task_fn::task;
use std::clone::Clone;
use std::convert::Into;
use std::default::Default;
use std::sync::Arc;
use std::sync::atomic::Ordering;

#[test]
fn backend_error_skips_target() {
    let mut b = MockBackendEmbedding::new();
    b.fail = true;
    let tg = Arc::new(MockTarget::default());
    let e = task("a").with_target(tg.clone()).run(&b).unwrap_err();
    assert_eq!(e, EmbeddingError::Backend(BackendErrorEmbedding("boom".into())));
    assert_eq!(tg.calls.load(Ordering::SeqCst), 0);
}
