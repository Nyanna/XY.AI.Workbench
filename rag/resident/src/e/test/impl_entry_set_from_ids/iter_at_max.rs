use crate::c::entry_set::EntrySet;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn iter_at_max() {
    let s = EntrySet::from_ids([u64::MAX, u64::MAX - 1, 0, 7, 7]);
    let v: Vec<_> = s.iter().collect();
    assert_eq!(v, vec![0, 7, u64::MAX - 1, u64::MAX]);
}
