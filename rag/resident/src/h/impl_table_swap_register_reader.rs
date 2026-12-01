use crate::d::published::Published;
use crate::a::reader_id::ReaderId;
use crate::b::reader_state::ReaderState;
use crate::g::table_swap::TableSwap;
use crate::c::tracker::Tracker;
use crate::a::lock::lock;

impl TableSwap {
    /// New readers start quiescent with the published epoch as reported epoch.
    pub(crate) fn register_reader(&self) -> ReaderId {
        let state = lock(&self.state);
        let mut tracker = lock(&self.tracker);
        let mut id = ReaderId(tracker.next_id);
        while tracker.readers.contains_key(&id) {
            id = ReaderId(id.0.wrapping_add(1));
        }
        tracker.next_id = id.0.wrapping_add(1);
        tracker
            .readers
            .insert(
                id,
                ReaderState {
                    reported: state.epoch,
                    quiescent: true,
                },
            );
        id
    }
}
