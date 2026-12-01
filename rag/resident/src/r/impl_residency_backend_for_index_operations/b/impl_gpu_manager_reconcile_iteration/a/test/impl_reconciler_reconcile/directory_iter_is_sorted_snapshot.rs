use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::slot::slot;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn directory_iter_is_sorted_snapshot() {
    let dir = ResidencyDirectory::new();
    for n in [5u64, 1, 9, 3] {
        dir.insert(id(n), slot(n as u32), Stamp(n));
    }
    let snap = dir.iter();
    dir.remove(id(5));
    dir.insert(id(7), slot(7), Stamp(7));
    let ids: Vec<u64> = snap.iter().map(|(i, _)| i.0).collect();
    assert_eq!(ids, vec![1, 3, 5, 9]);
    assert_eq!(dir.len(), 4);
}
