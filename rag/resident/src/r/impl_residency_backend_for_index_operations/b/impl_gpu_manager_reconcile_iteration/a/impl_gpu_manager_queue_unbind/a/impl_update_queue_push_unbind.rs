use crate::b::entry_ref::EntryRef;
use crate::b::slot_ref::SlotRef;
use crate::a::stamp::Stamp;
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
use crate::a::update_kind::UpdateKind::Unbind;

impl UpdateQueue {
    /// Replaces any pending update of the same `entry.entry`.
    pub(crate) fn push_unbind(&self, entry: EntryRef, slot: SlotRef, stamp: Stamp) {
        self.push(Update {
            entry,
            slot,
            stamp,
            kind: Unbind,
        });
    }
}

#[cfg(test)]
#[path = "test/impl_update_queue_push_unbind.rs"]
mod tests;
