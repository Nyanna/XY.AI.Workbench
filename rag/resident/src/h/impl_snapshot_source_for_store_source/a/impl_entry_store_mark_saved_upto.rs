use crate::e::entry_store::EntryStore;
use std::sync::atomic::Ordering;

impl EntryStore {
    pub(crate) fn mark_saved_upto(&self, seq: u64) {
        self.saved_seq.fetch_max(seq, Ordering::SeqCst);
    }
}
