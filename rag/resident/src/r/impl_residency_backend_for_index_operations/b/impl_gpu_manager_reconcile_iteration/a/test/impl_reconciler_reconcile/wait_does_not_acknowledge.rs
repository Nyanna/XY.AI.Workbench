#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::e::reconciler::Reconciler;
use crate::b::reconciliation::Reconciliation;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::setup_reconcile::setupReconcile;

#[test]
fn wait_does_not_acknowledge() {
    let (mem, idx) = setupReconcile();
    let mut r = Reconciler::new(&idx);
    mem.put(1, 1);
    assert!(r.wait());
    assert!(r.wait());
    assert!(r.pending());
    r.reconcile(&ResidencyDirectory::new()).unwrap();
    assert!(! r.pending());
}
