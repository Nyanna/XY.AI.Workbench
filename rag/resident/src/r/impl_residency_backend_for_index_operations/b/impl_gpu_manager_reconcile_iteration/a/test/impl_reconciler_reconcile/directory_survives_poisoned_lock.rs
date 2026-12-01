use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::slot::slot;
use std::clone::Clone;
use std::option::Option::None;
use std::sync::Arc;
use std::thread;

#[test]
fn directory_survives_poisoned_lock() {
    let dir = Arc::new(ResidencyDirectory::new());
    let d2 = dir.clone();
    let _ = thread::spawn(move || {
            let _guard = d2.map.lock().unwrap();
            panic!("poison");
        })
        .join();
    assert!(dir.map.is_poisoned());
    assert_eq!(dir.insert(id(1), slot(0), Stamp(1)), None);
    assert_eq!(dir.len(), 1);
}
