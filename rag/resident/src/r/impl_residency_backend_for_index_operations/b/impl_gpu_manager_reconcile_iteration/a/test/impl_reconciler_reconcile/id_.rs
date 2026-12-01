use crate::a::entry_id::EntryId;

pub(crate) fn id(n: u64) -> EntryId {
    EntryId(n)
}
