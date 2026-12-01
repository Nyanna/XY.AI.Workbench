use crate::f::entry_address::EntryAddress;
use crate::a::segment_id::SegmentId;

impl EntryAddress {
    pub(crate) fn id(&self) -> SegmentId {
        self.id
    }
}
