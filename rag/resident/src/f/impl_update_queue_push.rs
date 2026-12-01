use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;
use crate::c::update::Update;
use crate::d::update_queue::UpdateQueue;

impl UpdateQueue {
    pub(crate) fn push(&self, update: Update) {
        self.lock_pending().insert(update.entry.entry, update);
    }
}
