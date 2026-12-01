use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::a::stamp::Stamp;

impl EntryIdentity {
    pub(crate) fn new(id: EntryId, stamp: Stamp) -> EntryIdentity {
        EntryIdentity { id, stamp }
    }
}
