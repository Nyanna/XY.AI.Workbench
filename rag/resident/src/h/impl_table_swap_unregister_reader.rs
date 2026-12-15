use crate::a::reader_id::ReaderId;
use crate::b::reader_state::ReaderState;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::c::tracker::Tracker;
use crate::a::lock::lock;
use std::result::Result;
use crate::c::table_swap_error::TableSwapError::UnknownReader;

impl TableSwap {
    pub(crate) fn unregister_reader(&self, id: ReaderId) -> Result<(), TableSwapError> {
        lock(&self.tracker)
            .readers
            .remove(&id)
            .map(|_| ())
            .ok_or(UnknownReader(id))
    }
}
