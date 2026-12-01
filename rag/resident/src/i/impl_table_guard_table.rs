use crate::c::segment_table::SegmentTable;
use crate::h::table_guard::TableGuard;

impl TableGuard<'_> {
    pub(crate) fn table(&self) -> &SegmentTable {
        &self.table
    }
}
