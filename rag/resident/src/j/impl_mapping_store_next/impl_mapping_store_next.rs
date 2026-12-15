use crate::g::address_map::AddressMap;
use crate::b::map_error::MapError;
use crate::h::mapping_store::MappingStore;
use std::result::Result;

impl MappingStore {
    /// Successor of the current map; basis for a new publication.
    pub(crate) fn next(&self) -> Result<AddressMap, MapError> {
        self.read().successor()
    }
}

#[cfg(test)]
#[path = "test/impl_mapping_store_next.rs"]
mod tests;
