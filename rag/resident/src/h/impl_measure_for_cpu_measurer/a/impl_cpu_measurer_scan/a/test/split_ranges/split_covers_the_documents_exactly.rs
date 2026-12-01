use crate::h::impl_measure_for_cpu_measurer::a::impl_cpu_measurer_scan::a::split_ranges::split_ranges;
use std::cmp::Ord;

#[test]
fn split_covers_the_documents_exactly() {
    for (docs, parts) in [(10, 1), (10, 3), (10, 10), (10, 16), (4000, 7), (1, 4)] {
        let ranges = split_ranges(docs, parts);
        assert!(ranges.len() <= parts.max(1));
        let mut next = 0;
        for r in &ranges {
            assert_eq!(r.start, next);
            assert!(r.end > r.start);
            next = r.end;
        }
        assert_eq!(next, docs);
    }
}
