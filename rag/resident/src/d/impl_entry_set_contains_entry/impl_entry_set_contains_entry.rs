use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;

impl EntrySet {
    pub(crate) fn contains_entry(&self, id: EntryId) -> bool {
        self.contains(id.0)
    }
}
