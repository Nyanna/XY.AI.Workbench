use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::eref_update::erefUpdate;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::sref::sref;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::st_::st;
use std::option::Option::None;

#[test]
fn latest_update_replaces_previous() {
    let q = UpdateQueue::new();
    q.push_unbind(erefUpdate(1), sref(1, 0), st(1));
    q.push_bind(erefUpdate(1), sref(1, 2), st(2));
    assert_eq!(q.depth(), 1);
    assert_eq!(q.deferred_writes(), 1);
    let u = q.get(EntryId(1)).unwrap();
    assert_eq!(u.kind, UpdateKind::Bind);
    assert_eq!(u.slot, sref(1, 2));
    assert_eq!(u.stamp, st(2));
    q.push_unbind(erefUpdate(1), sref(1, 2), st(3));
    assert_eq!(q.deferred_writes(), 0);
    assert_eq!(q.get(EntryId(1)).unwrap().kind, UpdateKind::Unbind);
    assert!(q.contains(EntryId(1)));
    assert!(! q.contains(EntryId(2)));
    assert_eq!(q.get(EntryId(2)), None);
}
