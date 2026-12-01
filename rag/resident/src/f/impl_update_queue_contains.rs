use crate::a::entry_id::EntryId;
use crate::c::update::Update;
use crate::d::update_queue::UpdateQueue;

impl UpdateQueue {
    pub(crate) fn contains(&self, id: EntryId) -> bool {
        self.lock_pending().contains_key(&id)
    }
}
