use crate::a::entry_id::EntryId;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::e::reconciler::Reconciler;
use crate::b::reconciliation::Reconciliation;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::setup_reconcile::setupReconcile;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::slot::slot;

#[test]
fn reconcile_stale_stamp_in_index_reloads() {
    let (mem, idx) = setupReconcile();
    mem.put(1, 1);
    let dir = ResidencyDirectory::new();
    dir.insert(id(1), slot(0), Stamp(1000));
    let mut r = Reconciler::new(&idx);
    let rec = r.reconcile(&dir).unwrap();
    assert_eq!(rec.reload, vec![id(1)]);
}
