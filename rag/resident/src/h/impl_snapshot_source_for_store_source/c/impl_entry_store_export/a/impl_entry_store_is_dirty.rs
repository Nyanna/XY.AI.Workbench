use crate::e::entry_store::EntryStore;
use std::sync::atomic::Ordering;

impl EntryStore {
    pub(crate) fn is_dirty(&self) -> bool {
        self.change_seq.load(Ordering::SeqCst) > self.saved_seq.load(Ordering::SeqCst)
    }
}
