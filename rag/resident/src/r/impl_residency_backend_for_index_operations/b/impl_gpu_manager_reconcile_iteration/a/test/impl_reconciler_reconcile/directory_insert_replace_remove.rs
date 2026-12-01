use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::slot::slot;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn directory_insert_replace_remove() {
    let dir = ResidencyDirectory::new();
    assert!(dir.is_empty());
    assert_eq!(dir.insert(id(1), slot(0), Stamp(5)), None);
    let prev = dir.insert(id(1), slot(3), Stamp(7)).unwrap();
    assert_eq!(prev.slot, slot(0));
    assert_eq!(prev.stamp, Stamp(5));
    assert_eq!(dir.len(), 1);
    assert_eq!(dir.get(id(1)).unwrap().slot, slot(3));
    assert_eq!(dir.stamp(id(1)), Some(Stamp(7)));
    assert_eq!(dir.remove(id(1)).unwrap().slot, slot(3));
    assert_eq!(dir.remove(id(1)), None);
    assert_eq!(dir.get(id(1)), None);
    assert_eq!(dir.stamp(id(1)), None);
    assert!(dir.is_empty());
}
