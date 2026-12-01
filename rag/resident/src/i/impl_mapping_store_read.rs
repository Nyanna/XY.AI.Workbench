use crate::g::address_map::AddressMap;
use crate::h::mapping_store::MappingStore;
use std::sync::RwLockReadGuard;

impl MappingStore {
    pub(crate) fn read(&self) -> RwLockReadGuard<'_, AddressMap> {
        self.current.read().unwrap_or_else(|e| e.into_inner())
    }
}
