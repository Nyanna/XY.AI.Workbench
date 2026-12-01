use crate::g::address_map::AddressMap;
use std::sync::RwLock;

/// Versioned holder of the published map.
pub(crate) struct MappingStore {
    pub(crate) current: RwLock<AddressMap>,
}

#[cfg(test)]
#[path = "test/mapping_store.rs"]
mod tests;
