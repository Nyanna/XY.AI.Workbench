use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::d::index::Index;
use crate::a::stamp::Stamp;
use std::option::Option;

impl EntryIdentity {
    pub(crate) fn of(index: &dyn Index, id: EntryId) -> Option<EntryIdentity> {
        index.stamp(id).map(|s| EntryIdentity::new(id, s))
    }
}
