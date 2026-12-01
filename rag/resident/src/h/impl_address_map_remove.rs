use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::a::segment_id::SegmentId;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::option::Option::None;
use std::option::Option::Some;
use std::sync::Arc;

impl AddressMap {
    /// `true` when the segment was present and has been removed.
    pub(crate) fn remove(&mut self, id: SegmentId) -> bool {
        match self.segments.iter().position(|e| e.id == id) {
            Some(pos) => {
                Arc::make_mut(&mut self.segments).remove(pos);
                true
            }
            None => false,
        }
    }
}
