use crate::a::entry_id::EntryId;
use crate::e::entry_store::EntryStore;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::a::open_error::OpenError;
use crate::a::stamp::Stamp;
use std::option::Option::Some;
use std::vec::Vec;
use tracing::error;

impl EntryStore {
    pub(crate) fn file_stamps(&self) -> Vec<(EntryId, Stamp)> {
        let Some(file) = &self.file else {
            return Vec::new();
        };
        file.stamps()
            .unwrap_or_else(|err| {
                error!(
                    path = % file.path().display(), cause = % err,
                    "stamps of unavailable index file"
                );
                Vec::new()
            })
    }
}
