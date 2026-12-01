use crate::a::entry_id::EntryId;
use crate::c::update::Update;
use crate::d::update_queue::UpdateQueue;

impl UpdateQueue {
    pub(crate) fn is_empty(&self) -> bool {
        self.lock_pending().is_empty()
    }
}
