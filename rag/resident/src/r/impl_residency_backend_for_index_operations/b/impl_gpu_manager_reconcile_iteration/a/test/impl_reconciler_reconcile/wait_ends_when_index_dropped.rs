#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::e::reconciler::Reconciler;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::setup_reconcile::setupReconcile;
use std::cmp::PartialOrd;
use std::mem::drop;
use std::thread;
use std::time::Duration;
use std::time::Instant;

#[test]
fn wait_ends_when_index_dropped() {
    let (mem, idx) = setupReconcile();
    let mut r = Reconciler::new(&idx);
    let h = thread::spawn(move || r.wait());
    thread::sleep(Duration::from_millis(50));
    drop(idx);
    drop(mem);
    let start = Instant::now();
    assert!(! h.join().unwrap());
    assert!(start.elapsed() < Duration::from_secs(2));
}
