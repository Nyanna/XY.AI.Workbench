use crate::g::address_map::AddressMap;
use crate::h::mapping_store::MappingStore;
use std::sync::RwLockWriteGuard;

impl MappingStore {
    pub(crate) fn write(&self) -> RwLockWriteGuard<'_, AddressMap> {
        self.current.write().unwrap_or_else(|e| e.into_inner())
    }
}
