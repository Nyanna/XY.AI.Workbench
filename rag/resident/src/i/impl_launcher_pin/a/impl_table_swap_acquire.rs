use crate::d::published::Published;
use crate::a::reader_id::ReaderId;
use crate::b::reader_state::ReaderState;
use crate::a::root_slot::RootSlot;
use crate::c::segment_table::SegmentTable;
use crate::h::table_guard::TableGuard;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::c::tracker::Tracker;
use crate::a::lock::lock;
use crate::c::table_swap_error::TableSwapError::NoTable;
use crate::c::table_swap_error::TableSwapError::UnknownReader;
use std::clone::Clone;
use std::cmp::Ord;
use std::result::Result::Ok;
use std::result::Result;

impl TableSwap {
    /// Pins the current version for `id`: the reader becomes active at that epoch.
    pub(crate) fn acquire(&self, id: ReaderId) -> Result<TableGuard<'_>, TableSwapError> {
        let state = lock(&self.state);
        let table = state.table.clone().ok_or(NoTable)?;
        let root = self.root.load_acquire();
        let epoch = table.epoch();
        let mut tracker = lock(&self.tracker);
        let reader = tracker
            .readers
            .get_mut(&id)
            .ok_or(UnknownReader(id))?;
        reader.quiescent = false;
        reader.reported = reader.reported.max(epoch);
        Ok(TableGuard {
            swap: self,
            reader: id,
            table,
            root,
        })
    }
}
