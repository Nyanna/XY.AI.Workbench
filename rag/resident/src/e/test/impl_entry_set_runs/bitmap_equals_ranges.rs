use crate::c::entry_set::EntrySet;
use crate::b::repr::Repr;
#[cfg(test)]
use crate::e::impl_entry_set_runs::tests::hash_of_scopes::hash_ofScopes;
#[cfg(test)]
use crate::e::impl_entry_set_runs::tests::is_bitmap::is_bitmap;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn bitmap_equals_ranges() {
    let ids: Vec<u64> = (0..2000).map(|i| i * 3).collect();
    let a = EntrySet::from_ids(ids.iter().copied());
    assert!(is_bitmap(& a));
    let b = EntrySet {
        repr: Repr::Runs(ids.iter().map(|&i| (i, i)).collect()),
        len: ids.len() as u128,
    };
    assert_eq!(a, b);
    assert_eq!(hash_ofScopes(& a), hash_ofScopes(& b));
    assert_eq!(a.iter().collect::< Vec < _ >> (), ids);
    assert_eq!(a.runs().len(), ids.len());
    assert!(a.contains(3) && ! a.contains(4));
}
