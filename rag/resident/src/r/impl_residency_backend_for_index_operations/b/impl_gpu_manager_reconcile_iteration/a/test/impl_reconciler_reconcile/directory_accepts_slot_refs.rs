use crate::a::entry_id::EntryId;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_reconciler_reconcile::tests::id_::id;

#[test]
fn directory_accepts_slot_refs() {
    
    let from_store: crate::b::slot_ref::SlotRef = crate::b::slot_ref::SlotRef {
        segment: crate::a::segment_id::SegmentId(3),
        slot: SlotKernel(4),
    };
    let dir = ResidencyDirectory::new();
    dir.insert(id(1), from_store, Stamp(1));
    assert_eq!(dir.get(id(1)).unwrap().slot, from_store);
}
