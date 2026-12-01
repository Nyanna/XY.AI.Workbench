use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;

impl AddressMap {
    pub(crate) fn len(&self) -> usize {
        self.segments.len()
    }
}
