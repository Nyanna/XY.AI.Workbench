use crate::g::address_map::AddressMap;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::eref_update::erefUpdate;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::map_with::map_with;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::sref::sref;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::st_::st;
use std::option::Option::None;

#[test]
fn unbind_unmapped_segment_warns_but_counts_and_removes() {
    let q = UpdateQueue::new();
    let dir = ResidencyDirectory::new();
    let map = map_with(&[(1, 0, 4)]);
    dir.insert(EntryId(1), sref(9, 0), Stamp(1));
    q.push_unbind(erefUpdate(1), sref(9, 0), st(2));
    assert_eq!(q.apply(& dir, & map), 1);
    assert_eq!(dir.get(EntryId(1)), None);
    assert_eq!(
        q.take_warnings(), vec![Warning::UnmappedTarget { entry : erefUpdate(1), slot : sref(9,
                                                                                             0), kind : UpdateKind::Unbind, }]
    );
    assert!(q.take_warnings().is_empty());
}
