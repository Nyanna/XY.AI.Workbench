use crate::g::address_map::AddressMap;
use crate::h::mapping_store::MappingStore;
use std::clone::Clone;

impl MappingStore {
    pub(crate) fn current(&self) -> AddressMap {
        self.read().clone()
    }
}
