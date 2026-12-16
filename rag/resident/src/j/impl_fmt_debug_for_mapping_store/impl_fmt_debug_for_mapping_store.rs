use crate::h::mapping_store::MappingStore;
use std::fmt;

impl fmt::Debug for MappingStore {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MappingStore").field("epoch", &self.epoch()).finish()
    }
}
