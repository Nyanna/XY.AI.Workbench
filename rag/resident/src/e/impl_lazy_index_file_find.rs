use crate::a::entry_id::EntryId;
use crate::b::entry_index::EntryIndex;
use crate::d::lazy_index_file::LazyIndexFile;
use crate::c::loaded_index::LoadedIndex;
use std::cmp::Ord;
use std::option::Option;

impl LazyIndexFile {
    pub(crate) fn find(loaded: &LoadedIndex, id: EntryId) -> Option<usize> {
        loaded.entries.binary_search_by(|e| e.id.cmp(&id)).ok()
    }
}
