use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
use crate::a::entry_id::EntryId;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_target::MockTarget;
use crate::c::task_result::TaskResult;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::task_fn::task;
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
