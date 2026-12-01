use crate::c::range_cursor::RangeCursor;
use crate::a::range_full::RangeFull;
use crate::b::region_handle::RegionHandle;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl RangeCursor {
    /// Reserves `len` bytes and returns the offset relative to the region start.
    pub(crate) fn advance(&mut self, len: u64) -> Result<u64, RangeFull> {
        let full = RangeFull { requested: len, remaining: self.remaining() };
        match self.pos.checked_add(len) {
            Some(next) if next <= self.region.len() => {
                let start = self.pos;
                self.pos = next;
                Ok(start)
            }
            _ => Err(full),
        }
    }
}
