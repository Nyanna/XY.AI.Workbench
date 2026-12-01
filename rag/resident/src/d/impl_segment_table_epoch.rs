use crate::a::epoch::Epoch;
use crate::c::segment_table::SegmentTable;

impl SegmentTable {
    pub(crate) fn epoch(&self) -> Epoch {
        self.epoch
    }
}
