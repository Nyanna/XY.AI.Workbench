use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::c::gpu_handle_factory::b::gpu_index_write_runner_for::a::register_write_kernel::register_write_kernel::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn concurrent_claims_have_one_winner() {
    let task = new_taskTask();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let task = task.clone();
            std::thread::spawn(move || task.claim().is_ok())
        })
        .collect();
    let wins = handles.into_iter().map(|h| h.join().unwrap()).filter(|w| *w).count();
    assert_eq!(wins, 1);
}
