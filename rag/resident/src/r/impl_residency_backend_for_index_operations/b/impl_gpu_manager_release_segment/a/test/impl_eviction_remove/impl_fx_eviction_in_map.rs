use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
#[cfg(test)]
use crate::l::impl_fx_eviction_add::a::fx_eviction::fx_eviction::FxEviction;
use crate::h::mapping_store::MappingStore;
use crate::a::segment_id::SegmentId;

impl FxEviction {
    pub(crate) fn in_map(&self, id: u64) -> bool {
        self.store.current().get(SegmentId(id)).is_some()
    }
}
