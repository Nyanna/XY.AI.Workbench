use crate::c::entry_set::EntrySet;
use std::clone::Clone;
use std::collections::BTreeSet;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn set_algebra_matches_reference() {
    let a_ids: Vec<u64> = (0..500).map(|i| i * 5).chain([u64::MAX]).collect();
    let b_ids: Vec<u64> = (0..500).map(|i| i * 7).chain([u64::MAX, 3]).collect();
    let a = EntrySet::from_ids(a_ids.clone());
    let b = EntrySet::from_ids(b_ids.clone());
    let sa: BTreeSet<u64> = a_ids.into_iter().collect();
    let sb: BTreeSet<u64> = b_ids.into_iter().collect();
    let u: Vec<_> = sa.union(&sb).copied().collect();
    let i: Vec<_> = sa.intersection(&sb).copied().collect();
    assert_eq!(a.union(& b).iter().collect::< Vec < _ >> (), u);
    assert_eq!(b.union(& a).iter().collect::< Vec < _ >> (), u);
    assert_eq!(a.intersection(& b).iter().collect::< Vec < _ >> (), i);
    assert!(a.intersection(& EntrySet::empty()).is_empty());
    assert_eq!(a.union(& EntrySet::empty()), a);
}
