use crate::a::entry_id::EntryId;
use crate::d::index::Index;
use crate::b::index_error::IndexError;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::mem_index_reconcile::MemIndexReconcile;
use crate::a::payload_ref::PayloadRef;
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
fn reconcile_echo_suppression() {
    let (mem, idx) = setupReconcile();
    let dir = ResidencyDirectory::new();
    let mut r = Reconciler::new(&idx);
    let s = idx
        .write(
            id(1),
            PayloadRef {
                vector: &[1],
                meta: &[],
            },
        )
        .unwrap();
    dir.insert(id(1), slot(0), s);
    let s2 = idx
        .write(
            id(1),
            PayloadRef {
                vector: &[2],
                meta: &[],
            },
        )
        .unwrap();
    assert!(dir.set_known_stamp(id(1), s2));
    let rec = r.reconcile(&dir).unwrap();
    assert!(rec.clean);
    assert_eq!(rec.current, 1);
    mem.put(1, 3);
    let rec = r.reconcile(&dir).unwrap();
    assert_eq!(rec.reload, vec![id(1)]);
}
