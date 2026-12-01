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
use std::cmp::PartialOrd;
use std::iter::Iterator;

#[test]
fn reconcile_ordering_and_disjointness() {
    let (mem, idx) = setupReconcile();
    let dir = ResidencyDirectory::new();
    for n in [40u64, 7, 23, 3, 15, 31, 11, 2, 19, 27] {
        let s = mem.put(n, 1);
        dir.insert(id(n), slot(n as u32), s);
    }
    let mut r = Reconciler::new(&idx);
    for n in [40u64, 3, 19] {
        mem.del(n);
    }
    for n in [31u64, 2, 11] {
        mem.put(n, 2);
    }
    let rec = r.reconcile(&dir).unwrap();
    assert!(rec.removed.windows(2).all(| w | w[0] < w[1]));
    assert!(rec.reload.windows(2).all(| w | w[0] < w[1]));
    assert!(rec.removed.iter().all(| e | ! rec.reload.contains(e)));
    assert_eq!(rec.removed.len() + rec.reload.len() + rec.current, 10);
}
