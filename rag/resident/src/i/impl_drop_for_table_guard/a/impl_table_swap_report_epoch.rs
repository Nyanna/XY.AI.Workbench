use crate::a::epoch::Epoch;
use crate::d::published::Published;
use crate::a::reader_id::ReaderId;
use crate::b::reader_state::ReaderState;
use crate::g::table_swap::TableSwap;
use crate::c::table_swap_error::TableSwapError;
use crate::c::tracker::Tracker;
use crate::a::lock::lock;
use crate::c::table_swap_error::TableSwapError::EpochAhead;
use crate::c::table_swap_error::TableSwapError::UnknownReader;
use std::cmp::Ord;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl TableSwap {
    /// Raises the reported epoch to `max(old, epoch)`; smaller values are ignored.
    pub(crate) fn report_epoch(
        &self,
        id: ReaderId,
        epoch: Epoch,
    ) -> Result<(), TableSwapError> {
        let state = lock(&self.state);
        let mut tracker = lock(&self.tracker);
        let reader = tracker
            .readers
            .get_mut(&id)
            .ok_or(UnknownReader(id))?;
        if epoch > state.epoch {
            return Err(EpochAhead {
                reported: epoch,
                published: state.epoch,
            });
        }
        reader.reported = reader.reported.max(epoch);
        Ok(())
    }
}
