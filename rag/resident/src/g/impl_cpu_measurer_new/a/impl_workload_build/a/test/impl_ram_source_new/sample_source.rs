use crate::b::ram_source::RamSource;
use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use std::option::Option::None;
use std::option::Option::Some;

pub(crate) fn sample_source() -> RamSource {
    let mut s = RamSource::new(2).unwrap();
    s.insert_segment(
        SegmentId(1),
        vec![
            Some(vec![1.0, 2.0, 3.0, 4.0]),
            None,
            Some(vec![]),
            Some(vec![5.0, 6.0]),
        ],
    )
    .unwrap();
    s
}
