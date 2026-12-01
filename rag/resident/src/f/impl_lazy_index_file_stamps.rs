use crate::a::entry_id::EntryId;
use crate::b::entry_index::EntryIndex;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use crate::a::stamp::Stamp;
use std::iter::Iterator;
use std::result::Result;
use std::vec::Vec;

impl LazyIndexFile {
    pub(crate) fn stamps(&self) -> Result<Vec<(EntryId, Stamp)>, OpenError> {
        self.loaded().map(|l| l.entries.iter().map(|e| (e.id, e.stamp)).collect())
    }
}
