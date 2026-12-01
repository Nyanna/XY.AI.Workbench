#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::e::reconciler::Reconciler;
use crate::b::reconciliation::Reconciliation;
use crate::d::residency_directory::ResidencyDirectory;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::setup_reconcile::setupReconcile;
use std::mem::drop;

#[test]
fn reconcile_none_when_index_dropped() {
    let (mem, idx) = setupReconcile();
    let mut r = Reconciler::new(&idx);
    drop(idx);
    drop(mem);
    assert!(r.reconcile(& ResidencyDirectory::new()).is_none());
    assert!(! r.wait());
}
