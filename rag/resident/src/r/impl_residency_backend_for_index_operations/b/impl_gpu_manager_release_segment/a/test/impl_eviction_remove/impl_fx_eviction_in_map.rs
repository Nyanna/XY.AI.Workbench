use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::r::impl_residency_backend_for_index_operations::b::impl_gpu_manager_release_segment::a::impl_eviction_remove::tests::fx_eviction::FxEviction;
use crate::h::mapping_store::MappingStore;
use crate::a::segment_id::SegmentId;

impl FxEviction {
    pub(crate) fn in_map(&self, id: u64) -> bool {
        self.store.current().get(SegmentId(id)).is_some()
    }
}
