use crate::g::address_map::AddressMap;
use crate::a::epoch::Epoch;
use crate::h::mapping_store::MappingStore;

impl MappingStore {
    pub(crate) fn epoch(&self) -> Epoch {
        self.read().epoch()
    }
}

#[cfg(test)]
#[path = "test/impl_mapping_store_epoch.rs"]
mod tests;
