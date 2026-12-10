use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::e::task_inner::TaskInner;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use std::clone::Clone;

#[test]
fn poisoned_payload_is_recovered() {
    let task = new_taskTask();
    let poisoner = task.clone();
    let _ = std::thread::spawn(move || {
            let _guard = poisoner.inner.payload.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert_eq!(task.claim().unwrap(), "data");
}
