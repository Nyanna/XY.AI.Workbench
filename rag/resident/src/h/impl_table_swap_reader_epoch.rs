use crate::a::epoch::Epoch;
use crate::a::reader_id::ReaderId;
use crate::b::reader_state::ReaderState;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::c::tracker::Tracker;
use crate::a::lock::lock;
use crate::c::table_swap_error::TableSwapError::UnknownReader;
use std::result::Result;

impl TableSwap {
    /// Reported epoch of the reader, independent of its quiescent flag.
    pub(crate) fn reader_epoch(&self, id: ReaderId) -> Result<Epoch, TableSwapError> {
        lock(&self.tracker)
            .readers
            .get(&id)
            .map(|reader| reader.reported)
            .ok_or(UnknownReader(id))
    }
}
