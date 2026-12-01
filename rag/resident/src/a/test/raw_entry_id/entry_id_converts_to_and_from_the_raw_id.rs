use crate::a::entry_id::EntryId;
use crate::a::raw_entry_id::RawEntryId;
use std::convert::From;

#[test]
fn entry_id_converts_to_and_from_the_raw_id() {
    assert_eq!(EntryId::from(7u64), EntryId(7));
    assert_eq!(RawEntryId::from(EntryId(9)), 9u64);
    assert_eq!(RawEntryId::from(EntryId(u64::MAX)), u64::MAX);
}
