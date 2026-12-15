use crate::e::entry_store::EntryStore;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl EntryStore {
    pub(crate) fn is_dirty(&self) -> bool {
        self.change_seq.load(SeqCst) > self.saved_seq.load(SeqCst)
    }
}
