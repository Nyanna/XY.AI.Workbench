use crate::c::table_swap_error::TableSwapError::UnknownReader;
use crate::a::reader_id::ReaderId;
use crate::b::reader_state::ReaderState;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::c::tracker::Tracker;
use crate::a::lock::lock;
use std::result::Result;

impl TableSwap {
    pub(crate) fn set_quiescent(
        &self,
        id: ReaderId,
        quiescent: bool,
    ) -> Result<(), TableSwapError> {
        lock(&self.tracker)
            .readers
            .get_mut(&id)
            .map(|reader| reader.quiescent = quiescent)
            .ok_or(UnknownReader(id))
    }
}
