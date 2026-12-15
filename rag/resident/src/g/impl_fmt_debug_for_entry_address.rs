use crate::a::addr::Addr;
use crate::f::entry_address::EntryAddress;
use crate::a::segment_id::SegmentId;
use std::fmt;
use std::fmt::Debug;
use std::fmt::Formatter;
use std::fmt::Result;

impl Debug for EntryAddress {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        f.debug_struct("Entry")
            .field("id", &self.id)
            .field("device_base", &self.device_base)
            .field("range", &self.range)
            .finish()
    }
}
