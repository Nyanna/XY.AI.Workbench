use crate::a::entry_id::EntryId;
use crate::c::entry_set::EntrySet;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn typed_entry_set_access_matches_the_raw_access() {
    let set = EntrySet::from_entry_ids([
        EntryId(5),
        EntryId(1),
        EntryId(5),
        EntryId(u64::MAX),
    ]);
    assert_eq!(set, EntrySet::from_ids([1, 5, u64::MAX]));
    assert!(set.contains_entry(EntryId(5)));
    assert!(! set.contains_entry(EntryId(2)));
    assert_eq!(
        set.entry_ids().collect::< Vec < _ >> (), vec![EntryId(1), EntryId(5),
        EntryId(u64::MAX)]
    );
}
