use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for AddressMap {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("AddressMap")
            .field("epoch", &self.epoch)
            .field("segments", &self.segments)
            .finish()
    }
}
