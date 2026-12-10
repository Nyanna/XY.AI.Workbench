use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::a::task_state::TaskState;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use std::clone::Clone;

#[test]
fn concurrent_claim_and_cancel_are_exclusive() {
    for _ in 0..200 {
        let task = new_taskTask();
        let a = task.clone();
        let b = task.clone();
        let claimer = std::thread::spawn(move || a.claim().is_ok());
        let canceller = std::thread::spawn(move || b.cancel());
        let claimed = claimer.join().unwrap();
        let cancelled = canceller.join().unwrap();
        assert_ne!(claimed, cancelled);
        let expected = if claimed { TaskState::Claimed } else { TaskState::Cancelled };
        assert_eq!(task.state(), expected);
    }
}
