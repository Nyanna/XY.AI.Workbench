use crate::a::entry_id::EntryId;
use crate::c::update::Update;
use crate::a::update_kind::UpdateKind;
use crate::d::update_queue::UpdateQueue;
use std::cmp::PartialEq;
use std::iter::Iterator;
use crate::a::update_kind::UpdateKind::Bind;

impl UpdateQueue {
    /// Number of pending binds.
    pub(crate) fn deferred_writes(&self) -> usize {
        self.lock_pending().values().filter(|u| u.kind == Bind).count()
    }
}
