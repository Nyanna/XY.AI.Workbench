#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::e::reconciler::Reconciler;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::setup_reconcile::setupReconcile;
use std::sync::Arc;

#[test]
fn reconciler_holds_index_weakly() {
    let (_mem, idx) = setupReconcile();
    let strong = Arc::strong_count(&idx);
    let _r = Reconciler::new(&idx);
    assert_eq!(Arc::strong_count(& idx), strong);
    assert_eq!(Arc::weak_count(& idx), 1);
}
