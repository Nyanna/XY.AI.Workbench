use crate::e::entry_store::EntryStore;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl EntryStore {
    pub(crate) fn change_seq(&self) -> u64 {
        self.change_seq.load(SeqCst)
    }
}
