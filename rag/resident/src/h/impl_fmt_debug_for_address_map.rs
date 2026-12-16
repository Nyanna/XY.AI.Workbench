use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use std::fmt;

impl fmt::Debug for AddressMap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AddressMap")
            .field("epoch", &self.epoch)
            .field("segments", &self.segments)
            .finish()
    }
}
