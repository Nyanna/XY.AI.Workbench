use std::sync::atomic::Ordering::SeqCst;
use crate::e::entry_store::EntryStore;

impl EntryStore {
    pub(crate) fn is_dirty(&self) -> bool {
        self.change_seq.load(SeqCst) > self.saved_seq.load(SeqCst)
    }
}
