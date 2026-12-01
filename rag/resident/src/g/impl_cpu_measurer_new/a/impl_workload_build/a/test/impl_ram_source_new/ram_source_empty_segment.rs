use crate::b::doc_source::DocSource;
use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use crate::a::slot_kernel::SlotKernel;
use std::option::Option::None;

#[test]
fn ram_source_empty_segment() {
    let mut s = RamSource::new(2).unwrap();
    s.insert_segment(SegmentId(5), vec![]).unwrap();
    assert_eq!(s.slot_count(SegmentId(5)), 0);
    assert_eq!(s.slot_offset(SegmentId(5), SlotKernel(0)), None);
}
