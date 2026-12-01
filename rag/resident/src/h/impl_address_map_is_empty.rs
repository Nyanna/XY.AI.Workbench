use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;

impl AddressMap {
    pub(crate) fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }
}
