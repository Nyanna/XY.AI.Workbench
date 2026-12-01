use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::slot::slot;

#[test]
fn directory_set_known_stamp_keeps_slot() {
    let dir = ResidencyDirectory::new();
    assert!(! dir.set_known_stamp(id(1), Stamp(9)));
    assert!(dir.is_empty());
    dir.insert(id(1), slot(4), Stamp(1));
    assert!(dir.set_known_stamp(id(1), Stamp(9)));
    let r = dir.get(id(1)).unwrap();
    assert_eq!(r.slot, slot(4));
    assert_eq!(r.stamp, Stamp(9));
}
