use crate::a::segment_id::SegmentId;
use std::cmp::PartialOrd;

#[test]
fn segment_ids_order_by_value() {
    assert!(SegmentId(1) < SegmentId(2));
    assert_eq!(SegmentId(3), SegmentId(3));
}
