use crate::h::mapping_store::MappingStore;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for MappingStore {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("MappingStore").field("epoch", &self.epoch()).finish()
    }
}
