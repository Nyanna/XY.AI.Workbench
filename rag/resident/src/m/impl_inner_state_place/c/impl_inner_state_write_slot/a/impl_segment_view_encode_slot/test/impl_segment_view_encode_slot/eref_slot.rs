use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;

pub(crate) fn erefSlot(id: u64, section: u32) -> EntryRef {
    EntryRef {
        entry: EntryId(id),
        section,
    }
}
