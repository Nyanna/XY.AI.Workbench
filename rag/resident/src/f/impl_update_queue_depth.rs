use crate::a::entry_id::EntryId;
use crate::c::update::Update;
use crate::d::update_queue::UpdateQueue;

impl UpdateQueue {
    /// Number of pending updates (unbinds and binds).
    pub(crate) fn depth(&self) -> usize {
        self.lock_pending().len()
    }
}
