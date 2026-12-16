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
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::eref_update::erefUpdate;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::map_with::map_with;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::sref::sref;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::st_::st;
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
