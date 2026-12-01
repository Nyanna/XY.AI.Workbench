#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::e::reconciler::Reconciler;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::setup_reconcile::setupReconcile;
use std::clone::Clone;
use std::thread;
use std::time::Duration;

#[test]
fn wait_wakes_on_publish() {
    let (mem, idx) = setupReconcile();
    let mut r = Reconciler::new(&idx);
    let writer = mem.clone();
    let h = thread::spawn(move || {
        thread::sleep(Duration::from_millis(50));
        writer.put(1, 1);
    });
    assert!(r.wait());
    h.join().unwrap();
}
