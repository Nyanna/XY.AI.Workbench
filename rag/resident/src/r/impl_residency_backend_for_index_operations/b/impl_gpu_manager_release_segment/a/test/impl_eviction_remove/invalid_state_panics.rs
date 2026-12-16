use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::a::task_state::TaskState;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use std::sync::atomic::Ordering::SeqCst;

#[test]
#[should_panic(expected = "invalid value")]
fn invalid_state_panics() {
    let task = new_taskTask();
    task.inner.state.store(200, SeqCst);
    let _ = task.state();
}
