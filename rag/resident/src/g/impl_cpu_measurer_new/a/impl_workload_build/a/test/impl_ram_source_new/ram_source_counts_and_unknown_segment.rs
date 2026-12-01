use crate::b::doc_source::DocSource;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_ram_source_new::tests::sample_source::sample_source;
use std::option::Option::None;

#[test]
fn ram_source_counts_and_unknown_segment() {
    let s = sample_source();
    assert_eq!(s.slot_count(SegmentId(1)), 4);
    assert_eq!(s.slot_count(SegmentId(2)), 0);
    assert_eq!(s.slot_offset(SegmentId(2), SlotKernel(0)), None);
    assert_eq!(s.slot_vectors(SegmentId(2), SlotKernel(0)), None);
}
