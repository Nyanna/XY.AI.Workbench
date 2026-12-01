use crate::a::query::Query;
use crate::a::shape_error::ShapeError;
use std::result::Result::Err;

#[test]
fn query_validation_order() {
    assert_eq!(Query::new(0, vec![]), Err(ShapeError::ZeroDim));
    assert_eq!(Query::new(0, vec![1.0]), Err(ShapeError::ZeroDim));
    assert_eq!(Query::new(4, vec![]), Err(ShapeError::EmptyData));
    assert_eq!(
        Query::new(4, vec![1.0; 6]),
        Err(ShapeError::NotMultipleOfDim { len: 6, dim: 4 })
    );
}
