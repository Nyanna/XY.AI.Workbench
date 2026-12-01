use crate::h::mapping_store::MappingStore;
use std::default::Default;

impl Default for MappingStore {
    fn default() -> Self {
        MappingStore::new()
    }
}
