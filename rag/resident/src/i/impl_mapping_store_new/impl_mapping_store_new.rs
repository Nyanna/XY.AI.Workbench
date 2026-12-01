use crate::g::address_map::AddressMap;
use crate::h::mapping_store::MappingStore;
use std::sync::RwLock;

impl MappingStore {
    pub(crate) fn new() -> MappingStore {
        MappingStore {
            current: RwLock::new(AddressMap::new(0)),
        }
    }
}
