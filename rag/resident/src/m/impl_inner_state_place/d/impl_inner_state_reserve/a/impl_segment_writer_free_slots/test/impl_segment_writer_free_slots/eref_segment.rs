use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;

pub(crate) fn erefSegment(id: u64) -> EntryRef {
    EntryRef {
        entry: EntryId(id),
        section: 0,
    }
}
