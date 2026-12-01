use crate::e::entry_store::EntryStore;
use crate::a::open_error::OpenError;
use crate::c::runtime::Runtime;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use std::option::Option;

impl EntryStore {
    pub(crate) fn max_stamp(&self) -> Option<Stamp> {
        let rt = self.runtime().ok()?;
        rt.counter.max()
    }
}
