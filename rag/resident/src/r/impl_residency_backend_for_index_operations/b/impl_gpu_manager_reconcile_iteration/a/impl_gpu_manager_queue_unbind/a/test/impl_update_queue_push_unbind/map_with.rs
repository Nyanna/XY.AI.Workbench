use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
#[cfg(test)]
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_reconcile_iteration::a::impl_gpu_manager_queue_unbind::a::impl_update_queue_push_unbind::tests::segment_update::segmentUpdate;

pub(crate) fn map_with(segments: &[(u64, u64, u32)]) -> AddressMap {
    let mut map = AddressMap::new(0);
    for &(id, offset, slots) in segments {
        map.add(segmentUpdate(id, offset, slots)).unwrap();
    }
    map
}
