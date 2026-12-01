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
use std::vec::Vec;

#[test]
fn reconcile_classifies_entries() {
    let (mem, idx) = setupReconcile();
    let dir = ResidencyDirectory::new();
    for n in 1..=5u64 {
        let s = mem.put(n, 1);
        dir.insert(id(n), slot(n as u32), s);
    }
    mem.put(100, 1);
    let mut r = Reconciler::new(&idx);
    mem.del(2);
    mem.put(4, 2);
    mem.del(5);
    mem.put(5, 2);
    let before = dir.iter();
    let rec = r.reconcile(&dir).unwrap();
    assert_eq!(rec.removed, vec![id(2)]);
    assert_eq!(rec.reload, vec![id(4), id(5)]);
    assert_eq!(rec.current, 2);
    assert!(! rec.clean);
    assert_eq!(rec.removed.len() + rec.reload.len() + rec.current, before.len());
    assert_eq!(dir.iter(), before);
    let mut deleted = Vec::new();
    rec.for_each_delete(|e| deleted.push(e));
    assert_eq!(deleted, rec.removed);
}
