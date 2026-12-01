use crate::e::entry_store::EntryStore;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::c::runtime::Runtime;
use crate::a::stamp::Stamp;
use crate::a::stamp_counter::StampCounter;
use crate::b::stamp_signal::StampSignal;
use std::option::Option::None;
use std::option::Option::Some;
use std::result::Result::Ok;
use std::result::Result;
use std::sync::Arc;

impl EntryStore {
    pub(crate) fn open_runtime(&self) -> Result<Runtime, OpenError> {
        let counter = match &self.file {
            Some(file) => file.stamp_counter()?,
            None => Arc::new(StampCounter::new()),
        };
        let signal = StampSignal::new(Stamp(counter.max_raw().unwrap_or(0)));
        Ok(Runtime { counter, signal })
    }
}
