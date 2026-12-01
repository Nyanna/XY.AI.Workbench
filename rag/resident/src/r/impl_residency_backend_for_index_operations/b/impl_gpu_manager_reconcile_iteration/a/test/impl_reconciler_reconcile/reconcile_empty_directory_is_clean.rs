use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::e::reconciler::Reconciler;
use crate::b::reconciliation::Reconciliation;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::setup_reconcile::setupReconcile;

#[test]
fn reconcile_empty_directory_is_clean() {
    let (mem, idx) = setupReconcile();
    mem.put(1, 1);
    let mut r = Reconciler::new(&idx);
    let dir = ResidencyDirectory::new();
    let rec = r.reconcile(&dir).unwrap();
    assert!(rec.clean);
    assert!(rec.removed.is_empty() && rec.reload.is_empty());
    assert_eq!(rec.current, 0);
}
