use crate::b::embedding_error::EmbeddingError;
use crate::d::embedding_task::EmbeddingTask;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::mock_backend_embedding::MockBackendEmbedding;
use crate::c::task_result::TaskResult;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::task_fn::task;
use std::ops::Index;
use std::sync::atomic::Ordering;

#[test]
fn concurrent_runs_are_independent() {
    let b = MockBackendEmbedding::new();
    let t = task("abcd");
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                let r = t.run(&b).unwrap();
                assert_eq!(r.as_embeddings().unwrap() [0] [0], 4.0);
            });
        }
    });
    assert_eq!(b.calls.load(Ordering::SeqCst), 4);
}
