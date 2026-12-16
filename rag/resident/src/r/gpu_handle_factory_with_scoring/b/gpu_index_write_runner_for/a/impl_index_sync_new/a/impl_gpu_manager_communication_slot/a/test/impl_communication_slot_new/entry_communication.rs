use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;

pub(crate) fn entryCommunication(n: u64) -> EntryRef {
    EntryRef {
        entry: EntryId(n),
        section: 0,
    }
}
