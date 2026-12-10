use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use crate::d::index::Index;
use crate::c::loaded_entry::LoadedEntry;
use crate::e::load_entry::load_entry::load_entry;
use std::ops::FnMut;
use std::option::Option;

pub(crate) fn load_candidates<F>(index: &dyn Index, candidates: &EntrySet, mut f: F)
where
    F: FnMut(EntryId, Option<LoadedEntry>),
{
    for id in candidates.entry_ids() {
        f(id, load_entry(index, id));
    }
}

#[cfg(test)]
#[path = "test/load_candidates.rs"]
mod tests;
