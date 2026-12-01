use crate::a::reader_id::ReaderId;
use crate::c::segment_table::SegmentTable;
use crate::h::table_guard::TableGuard;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use std::ops::Drop;

impl Drop for TableGuard<'_> {
    fn drop(&mut self) {
        let _ = self.swap.report_epoch(self.reader, self.table.epoch());
    }
}
