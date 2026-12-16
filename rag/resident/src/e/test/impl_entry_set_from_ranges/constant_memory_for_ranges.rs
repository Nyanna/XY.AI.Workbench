use crate::b::repr::Repr::Runs;
use crate::c::entry_set::EntrySet;

#[test]
fn constant_memory_for_ranges() {
    let s = EntrySet::from_ranges([0..u64::MAX]);
    match &s.repr {
        Runs(v) => assert_eq!(v.len(), 1),
        _ => panic!("expected runs"),
    }
    assert_eq!(s.len(), u64::MAX as u128);
}
