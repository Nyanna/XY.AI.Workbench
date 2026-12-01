use crate::a::entry_id::EntryId;
use crate::b::entry_index::EntryIndex;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use crate::a::open_error::OpenError;
use crate::a::stamp::Stamp;
use std::ops::Index;
use std::option::Option;
use std::result::Result;

impl LazyIndexFile {
    pub(crate) fn stamp(&self, id: EntryId) -> Result<Option<Stamp>, OpenError> {
        self.loaded().map(|l| Self::find(l, id).map(|i| l.entries[i].stamp))
    }
}

#[cfg(test)]
#[path = "test/impl_lazy_index_file_stamp.rs"]
mod tests;
