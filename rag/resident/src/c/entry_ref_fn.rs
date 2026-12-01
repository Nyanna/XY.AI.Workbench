use crate::a::entry_id::EntryId;
use crate::b::entry_ref::EntryRef;

pub(crate) fn entry_ref(id: EntryId) -> EntryRef {
    EntryRef { entry: id, section: 0 }
}
