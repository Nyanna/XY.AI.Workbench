use crate::b::doc_source::DocSource;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use crate::a::slot_kernel::SlotKernel;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_ram_source_new::tests::sample_source::sample_source;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn ram_source_insert_rejects_bad_length_without_effect() {
    let mut s = sample_source();
    let r = s.insert_segment(SegmentId(1), vec![Some(vec![1.0, 2.0]), Some(vec![1.0; 3])]);
    assert_eq!(r, Err(ShapeError::NotMultipleOfDim { len: 3, dim: 2 }));
    assert_eq!(s.slot_count(SegmentId(1)), 4);
    assert_eq!(s.slot_offset(SegmentId(1), SlotKernel(3)), Some(16));
    let r = s.insert_segment(SegmentId(9), vec![Some(vec![1.0])]);
    assert!(r.is_err());
    assert_eq!(s.slot_count(SegmentId(9)), 0);
}
