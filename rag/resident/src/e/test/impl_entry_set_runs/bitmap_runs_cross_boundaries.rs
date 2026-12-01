use crate::c::entry_set::EntrySet;
use std::clone::Clone;
use std::collections::BTreeSet;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

#[test]
fn bitmap_runs_cross_boundaries() {
    let mut ranges = vec![60..70, 65530..65545, 131000..131100];
    for i in 0..100u64 {
        ranges.push(1_000_000 + i * 2..1_000_000 + i * 2 + 1);
    }
    let a = EntrySet::from_ranges(ranges.clone());
    let expect: BTreeSet<u64> = ranges.into_iter().flatten().collect();
    assert_eq!(
        a.iter().collect::< Vec < _ >> (), expect.iter().copied().collect::< Vec < _ >>
        ()
    );
    assert_eq!(a.len(), expect.len() as u128);
    let runs = a.runs();
    for w in runs.windows(2) {
        assert!(* w[0].end() + 1 < * w[1].start());
    }
}
