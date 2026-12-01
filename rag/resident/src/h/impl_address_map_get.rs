use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::a::segment_id::SegmentId;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option;

impl AddressMap {
    pub(crate) fn get(&self, id: SegmentId) -> Option<&EntryAddress> {
        self.segments.iter().find(|e| e.id == id)
    }
}
