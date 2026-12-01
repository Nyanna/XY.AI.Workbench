use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use std::option::Option;

impl AddressMap {
    /// Segment whose range contains the arena address.
    pub(crate) fn lookup(&self, addr: u64) -> Option<&EntryAddress> {
        let pos = self.segments.partition_point(|e| e.range.start <= addr);
        let entry = self.segments.get(pos.checked_sub(1)?)?;
        (addr < entry.range.end).then_some(entry)
    }
}
