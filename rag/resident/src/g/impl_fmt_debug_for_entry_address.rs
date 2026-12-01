use crate::a::addr::Addr;
use crate::f::entry_address::EntryAddress;
use crate::a::segment_id::SegmentId;
use std::fmt;

impl fmt::Debug for EntryAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Entry")
            .field("id", &self.id)
            .field("device_base", &self.device_base)
            .field("range", &self.range)
            .finish()
    }
}
