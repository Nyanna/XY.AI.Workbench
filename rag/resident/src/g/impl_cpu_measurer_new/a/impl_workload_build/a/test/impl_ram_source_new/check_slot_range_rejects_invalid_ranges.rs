use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::check_slot_range::check_slot_range;
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_ram_source_new::tests::sample_source::sample_source;
use std::ops::Fn;
use std::result::Result::Err;
use crate::b::source_error_query::SourceErrorQuery::SlotRange;

#[test]
fn check_slot_range_rejects_invalid_ranges() {
    let s = sample_source();
    let seg = SegmentId(1);
    let err = |start, end| {
        Err(SlotRange {
            segment: seg,
            start,
            end,
            slot_count: 4,
        })
    };
    assert_eq!(check_slot_range(&s, seg, 0..5), err(0, 5));
    assert_eq!(check_slot_range(&s, seg, 5..5), err(5, 5));
    #[allow(clippy::reversed_empty_ranges)]
    let reversed = 3..2;
    assert_eq!(check_slot_range(&s, seg, reversed), err(3, 2));
}
