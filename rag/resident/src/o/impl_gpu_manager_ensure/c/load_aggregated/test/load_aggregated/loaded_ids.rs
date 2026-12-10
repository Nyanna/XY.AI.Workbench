use crate::a::entry_id::EntryId;
use crate::c::loaded_entry::LoadedEntry;
use crate::o::impl_gpu_manager_ensure::a::loaded_load::LoadedLoad;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn loaded_ids(loaded: &LoadedLoad) -> Vec<u64> {
    loaded.iter().map(|(id, _)| id.0).collect()
}
