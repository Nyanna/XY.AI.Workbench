use crate::a::epoch::Epoch;
use crate::c::segment_table::SegmentTable;
use crate::h::table_guard::TableGuard;

impl TableGuard<'_> {
    pub(crate) fn epoch(&self) -> Epoch {
        self.table.epoch()
    }
}
