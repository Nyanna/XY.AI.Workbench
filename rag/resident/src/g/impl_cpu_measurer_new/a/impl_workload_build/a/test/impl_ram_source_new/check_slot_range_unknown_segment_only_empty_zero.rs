use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::check_slot_range::check_slot_range;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_ram_source_new::tests::sample_source::sample_source;
use std::result::Result::Err;
use std::result::Result::Ok;

#[test]
fn check_slot_range_unknown_segment_only_empty_zero() {
    let s = sample_source();
    let seg = SegmentId(77);
    assert_eq!(check_slot_range(&s, seg, 0..0), Ok(()));
    assert_eq!(
        check_slot_range(&s, seg, 0..1),
        Err(SourceErrorQuery::SlotRange {
            segment: seg,
            start: 0,
            end: 1,
            slot_count: 0
        })
    );
    assert!(check_slot_range(&s, seg, 1..1).is_err());
}
