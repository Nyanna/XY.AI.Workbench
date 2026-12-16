use crate::g::address_map::AddressMap;
use crate::f::entry_address::EntryAddress;
use crate::b::map_error::MapError;
use crate::a::segment_id::SegmentId;
use crate::b::map_error::MapError::DuplicateId;
use crate::b::map_error::MapError::EmptySegment;
use crate::b::map_error::MapError::Overlap;
use std::cmp::PartialEq;
use std::iter::Iterator;
use std::ops::Index;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl AddressMap {
    pub(crate) fn add(&mut self, entry: EntryAddress) -> Result<(), MapError> {
        let range = entry.range();
        if range.start >= range.end {
            return Err(EmptySegment);
        }
        if self.segments.iter().any(|e| e.id == entry.id) {
            return Err(DuplicateId(entry.id));
        }
        let pos = self.segments.partition_point(|e| e.range.start < range.start);
        if pos > 0 {
            let prev = &self.segments[pos - 1];
            if prev.range.end > range.start {
                return Err(Overlap { with: prev.id });
            }
        }
        if let Some(next) = self.segments.get(pos) {
            if next.range.start < range.end {
                return Err(Overlap { with: next.id });
            }
        }
        Arc::make_mut(&mut self.segments).insert(pos, entry);
        Ok(())
    }
}
