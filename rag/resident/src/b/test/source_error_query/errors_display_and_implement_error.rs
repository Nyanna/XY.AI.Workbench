use crate::a::segment_id::SegmentId;
use crate::a::shape_error::ShapeError;
use crate::b::source_error_query::SourceErrorQuery;
use std::marker::Send;
use std::marker::Sync;
use std::string::ToString;
use crate::a::shape_error::ShapeError::NotMultipleOfDim;
use crate::b::source_error_query::SourceErrorQuery::SlotRange;
use std::error::Error;

#[test]
fn errors_display_and_implement_error() {
    fn is_error<E: Error + Send + Sync>(_: &E) {}
    let a = NotMultipleOfDim { len: 5, dim: 4 };
    let b = SlotRange {
        segment: SegmentId(3),
        start: 1,
        end: 9,
        slot_count: 4,
    };
    is_error(&a);
    is_error(&b);
    assert!(a.to_string().contains('5'));
    assert!(b.to_string().contains("1..9"));
    assert!(!ShapeError::ZeroDim.to_string().is_empty());
    assert!(!ShapeError::EmptyData.to_string().is_empty());
    assert!(!ShapeError::DimMismatch { expected: 1, got: 2 }
        .to_string()
        .is_empty());
}
