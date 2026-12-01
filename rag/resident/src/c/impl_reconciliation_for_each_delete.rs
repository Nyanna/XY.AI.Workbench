use crate::a::entry_id::EntryId;
use crate::b::reconciliation::Reconciliation;
use std::ops::FnMut;

impl Reconciliation {
    /// Calls `f` for every removed entry in ascending order.
    pub(crate) fn for_each_delete<F: FnMut(EntryId)>(&self, mut f: F) {
        for id in &self.removed {
            f(*id);
        }
    }
}
