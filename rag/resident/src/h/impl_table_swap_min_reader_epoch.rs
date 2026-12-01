use crate::a::epoch::Epoch;
use crate::d::published::Published;
use crate::a::reader_id::ReaderId;
use crate::b::reader_state::ReaderState;
use crate::g::table_swap::TableSwap;
use crate::c::tracker::Tracker;
use crate::a::lock::lock;
use std::cmp::Ord;
use std::iter::Iterator;

impl TableSwap {
    /// Minimum over active readers' reported epochs and the published epoch
    /// (which stands in for quiescent readers). Never above the published epoch.
    pub(crate) fn min_reader_epoch(&self) -> Epoch {
        let state = lock(&self.state);
        let tracker = lock(&self.tracker);
        tracker
            .readers
            .values()
            .filter(|reader| !reader.quiescent)
            .map(|reader| reader.reported)
            .fold(state.epoch, Epoch::min)
    }
}
