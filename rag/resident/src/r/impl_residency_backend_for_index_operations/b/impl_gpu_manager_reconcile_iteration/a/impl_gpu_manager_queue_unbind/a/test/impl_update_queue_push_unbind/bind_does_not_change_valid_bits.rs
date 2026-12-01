use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::entry_ref::EntryRef;
use crate::d::residency_directory::ResidencyDirectory;
use crate::a::segment_id::SegmentId;
use crate::c::slot_error::SlotError;
use crate::a::slot_kernel::SlotKernel;
use crate::b::slot_ref::SlotRef;
use crate::a::slot_states::SlotStates;
use crate::a::stamp::Stamp;
use crate::d::update_queue::UpdateQueue;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::eref_update::erefUpdate;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::map_with::map_with;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::sref::sref;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::st_::st;
use std::clone::Clone;
use std::sync::Arc;

#[test]
fn bind_does_not_change_valid_bits() {
    let q = UpdateQueue::new();
    let dir = ResidencyDirectory::new();
    let map = map_with(&[(1, 0, 4)]);
    let states = Arc::clone(map.get(SegmentId(1)).unwrap().states());
    states.set_filled(SlotKernel(1), 3).unwrap();
    q.push_bind(erefUpdate(1), sref(1, 1), st(1));
    q.apply(&dir, &map);
    assert!(states.is_valid(SlotKernel(1)));
    assert!(! states.is_valid(SlotKernel(0)));
    q.push_unbind(erefUpdate(1), sref(1, 1), st(2));
    q.apply(&dir, &map);
    assert!(states.is_valid(SlotKernel(1)));
}
