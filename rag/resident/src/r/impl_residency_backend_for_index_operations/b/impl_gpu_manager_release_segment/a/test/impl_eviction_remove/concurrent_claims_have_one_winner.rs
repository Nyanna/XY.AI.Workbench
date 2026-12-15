use crate::b::claim_error_task::ClaimErrorTask;
use crate::f::task::Task;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::new_task_task::new_taskTask;
use std::clone::Clone;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::thread::spawn;
use std::vec::Vec;

#[test]
fn concurrent_claims_have_one_winner() {
    let task = new_taskTask();
    let handles: Vec<_> = (0..8)
        .map(|_| {
            let task = task.clone();
            spawn(move || task.claim().is_ok())
        })
        .collect();
    let wins = handles.into_iter().map(|h| h.join().unwrap()).filter(|w| *w).count();
    assert_eq!(wins, 1);
}
