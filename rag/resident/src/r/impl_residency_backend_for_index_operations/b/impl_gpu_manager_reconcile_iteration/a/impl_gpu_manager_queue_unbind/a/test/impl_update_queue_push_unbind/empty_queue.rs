use crate::g::address_map::AddressMap;
use crate::d::residency_directory::ResidencyDirectory;
use crate::d::update_queue::UpdateQueue;
use crate::c::warning::Warning;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::map_with::map_with;

#[test]
fn empty_queue() {
    let q = UpdateQueue::new();
    let dir = ResidencyDirectory::new();
    let map = map_with(&[(1, 0, 4)]);
    assert!(q.is_empty());
    assert_eq!(q.depth(), 0);
    assert_eq!(q.deferred_writes(), 0);
    assert_eq!(q.apply(& dir, & map), 0);
    assert!(q.take_warnings().is_empty());
}
