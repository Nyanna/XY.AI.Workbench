use crate::c::entry_set::EntrySet;

impl EntrySet {
    pub(crate) fn is_empty(&self) -> bool {
        self.len == 0
    }
}
