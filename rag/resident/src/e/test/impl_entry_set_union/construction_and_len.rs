use crate::c::entry_set::EntrySet;
use std::default::Default;

#[test]
fn construction_and_len() {
    let s = EntrySet::from_ranges([5..5, 9..3, 10..20, 15..30, 30..31, 0..2]);
    assert_eq!(s.runs(), vec![0..= 1, 10..= 30]);
    assert_eq!(s.len(), 23);
    let full = EntrySet::from_ranges([0..u64::MAX])
        .union(&EntrySet::from_ids([u64::MAX]));
    assert_eq!(full.len(), 1u128 << 64);
    assert!(full.contains(0) && full.contains(u64::MAX));
    assert_eq!(full.runs(), vec![0..= u64::MAX]);
    assert!(EntrySet::empty().is_empty());
    assert_eq!(EntrySet::default(), EntrySet::empty());
}
