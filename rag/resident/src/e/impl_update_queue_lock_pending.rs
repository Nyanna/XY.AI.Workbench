use crate::a::entry_id::EntryId;
use crate::c::update::Update;
use crate::d::update_queue::UpdateQueue;
use std::collections::BTreeMap;
use std::sync::MutexGuard;

impl UpdateQueue {
    pub(crate) fn lock_pending(&self) -> MutexGuard<'_, BTreeMap<EntryId, Update>> {
        self.pending.lock().unwrap_or_else(|e| e.into_inner())
    }
}
