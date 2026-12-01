use crate::e::entry_store::EntryStore;
use crate::a::open_error::OpenError;
use crate::c::runtime::Runtime;
use std::clone::Clone;
use std::result::Result;

impl EntryStore {
    pub(crate) fn runtime(&self) -> Result<&Runtime, OpenError> {
        self.runtime.get_or_init(|| self.open_runtime()).as_ref().map_err(|e| e.clone())
    }
}
