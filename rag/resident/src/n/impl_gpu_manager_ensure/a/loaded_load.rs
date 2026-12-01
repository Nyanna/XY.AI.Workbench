use crate::a::entry_id::EntryId;
use crate::c::loaded_entry::LoadedEntry;
use std::option::Option;
use std::vec::Vec;

/// Loaded entries of one index, ascending by ID; `None` means missing in the index.
pub(crate) type LoadedLoad = Vec<(EntryId, Option<LoadedEntry>)>;
