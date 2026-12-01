use crate::b::doc_source::DocSource;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_ram_source_new::tests::sample_source::sample_source;
use std::ops::Index;
use std::option::Option::None;
use std::option::Option::Some;

#[test]
fn ram_source_insert_replaces_segment() {
    let mut s = sample_source();
    s.insert_segment(SegmentId(1), vec![None, Some(vec![7.0, 8.0])])
        .unwrap();
    assert_eq!(s.slot_count(SegmentId(1)), 2);
    assert_eq!(s.slot_offset(SegmentId(1), SlotKernel(1)), Some(0));
    assert_eq!(s.slot_vectors(SegmentId(1), SlotKernel(0)), None);
    assert_eq!(s.slot_vectors(SegmentId(1), SlotKernel(1)), Some(&[7.0, 8.0][..]));
    assert_eq!(s.slot_offset(SegmentId(1), SlotKernel(2)), None);
}
