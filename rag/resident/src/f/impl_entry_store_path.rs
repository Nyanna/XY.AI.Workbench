use crate::e::entry_store::EntryStore;
use crate::d::lazy_index_file::LazyIndexFile;
use std::option::Option;
use std::path::Path;

impl EntryStore {
    pub(crate) fn path(&self) -> Option<&Path> {
        self.file.as_ref().map(|file| file.path())
    }
}
