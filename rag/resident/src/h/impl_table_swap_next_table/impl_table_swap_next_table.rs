use crate::d::published::Published;
use crate::b::region_handle::RegionHandle;
use crate::c::segment_table::SegmentTable;
use crate::g::table_swap::TableSwap;
use crate::a::lock::lock;
use std::clone::Clone;
use std::option::Option::None;
use std::option::Option::Some;

impl TableSwap {
    /// Independent copy of the current table with epoch = published + 1.
    pub(crate) fn next_table(&self) -> SegmentTable {
        let state = lock(&self.state);
        let epoch = state.epoch.saturating_add(1);
        match &state.table {
            Some(table) => {
                SegmentTable {
                    epoch,
                    segments: table.segments.clone(),
                }
            }
            None => SegmentTable::new(epoch),
        }
    }
}
