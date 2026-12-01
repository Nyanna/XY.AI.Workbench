use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use std::convert::From;
use std::iter::Iterator;

impl EntrySet {
    pub(crate) fn entry_ids(&self) -> impl Iterator<Item = EntryId> + '_ {
        self.iter().map(EntryId::from)
    }
}

#[cfg(test)]
#[path = "test/impl_entry_set_entry_ids.rs"]
mod tests;
