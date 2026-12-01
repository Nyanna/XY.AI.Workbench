use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;

impl AddressMap {
    /// Segments in ascending address order.
    pub(crate) fn segments(&self) -> &[EntryAddress] {
        &self.segments
    }
}
