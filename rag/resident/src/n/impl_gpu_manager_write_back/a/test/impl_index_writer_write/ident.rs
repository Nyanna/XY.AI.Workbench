use crate::a::entry_id::EntryId;
use crate::b::entry_identity::EntryIdentity;
use crate::a::stamp::Stamp;

pub(crate) fn ident(id: u64, raw: u64) -> EntryIdentity {
    EntryIdentity::new(EntryId(id), Stamp(raw))
}
