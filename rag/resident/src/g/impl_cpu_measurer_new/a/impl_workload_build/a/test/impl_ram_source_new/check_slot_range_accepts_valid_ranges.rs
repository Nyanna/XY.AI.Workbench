use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::b::source_error_query::SourceErrorQuery;
use crate::c::check_slot_range::check_slot_range;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_ram_source_new::tests::sample_source::sample_source;
use std::result::Result::Ok;

#[test]
fn check_slot_range_accepts_valid_ranges() {
    let s = sample_source();
    let seg = SegmentId(1);
    assert_eq!(check_slot_range(&s, seg, 0..4), Ok(()));
    assert_eq!(check_slot_range(&s, seg, 1..3), Ok(()));
    assert_eq!(check_slot_range(&s, seg, 0..0), Ok(()));
    assert_eq!(check_slot_range(&s, seg, 4..4), Ok(()));
}
