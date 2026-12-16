use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::thread::spawn;

#[test]
fn poisoned_payload_is_recovered() {
    let task = new_taskTask();
    let poisoner = task.clone();
    let _ = spawn(move || {
            let _guard = poisoner.inner.payload.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert_eq!(task.claim().unwrap(), "data");
}
