use crate::g::address_map::AddressMap;
use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::d::residency_directory::ResidencyDirectory;
use crate::c::resident_reconcile::ResidentReconcile;
use crate::e::slot_assignment::SlotAssignment;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::assignment_of::assignment_of;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::eref_update::erefUpdate;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::map_with::map_with;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::sref::sref;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::st_::st;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn bind_occupied_is_rejected_and_old_binding_stays_released() {
    let q = UpdateQueue::new();
    let dir = ResidencyDirectory::new();
    let map = map_with(&[(1, 0, 4)]);
    let a = assignment_of(&map, 1);
    q.push_bind(erefUpdate(1), sref(1, 0), st(1));
    q.apply(&dir, &map);
    a.bind(SlotKernel(2), erefUpdate(2)).unwrap();
    q.push_bind(erefUpdate(1), sref(1, 2), st(2));
    assert_eq!(q.apply(& dir, & map), 0);
    assert_eq!(a.lookup(SlotKernel(0)), None);
    assert_eq!(a.lookup(SlotKernel(2)), Some(erefUpdate(2)));
    let r = dir.get(EntryId(1)).unwrap();
    assert_eq!(r.slot, sref(1, 0));
    assert_eq!(r.stamp, st(1));
    assert_eq!(
        q.take_warnings(), vec![Warning::BindRejected { entry : erefUpdate(1), slot : sref(1,
                                                                                           2), }]
    );
}
