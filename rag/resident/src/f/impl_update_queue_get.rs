use crate::a::entry_id::EntryId;
use crate::c::update::Update;
use crate::d::update_queue::UpdateQueue;
use std::option::Option;

impl UpdateQueue {
    pub(crate) fn get(&self, id: EntryId) -> Option<Update> {
        self.lock_pending().get(&id).copied()
    }
}
