use crate::e::entry_store::EntryStore;
use std::sync::atomic::Ordering;

impl EntryStore {
    pub(crate) fn change_seq(&self) -> u64 {
        self.change_seq.load(Ordering::SeqCst)
    }
}
