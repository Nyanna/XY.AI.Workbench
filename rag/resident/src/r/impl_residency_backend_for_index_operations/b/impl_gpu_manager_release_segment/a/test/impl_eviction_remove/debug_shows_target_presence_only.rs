use crate::d::embedding_task::EmbeddingTask;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::mock_target::MockTarget;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::task_fn::task;
use std::default::Default;
use std::sync::Arc;

#[test]
fn debug_shows_target_presence_only() {
    let tg = Arc::new(MockTarget::default());
    let s = format!("{:?}", task("a").with_target(tg));
    assert!(s.contains("target: true"));
    assert!(format!("{:?}", task("a")) .contains("target: false"));
}
