use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
use std::result::Result::Err;

#[test]
fn batch_new_is_empty() {
    let b = QueryBatch::new(8).unwrap();
    assert!(b.is_empty());
    assert_eq!(b.len(), 0);
    assert_eq!(b.dim(), 8);
    assert_eq!(QueryBatch::new(0), Err(ShapeError::ZeroDim));
}
