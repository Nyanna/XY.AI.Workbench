use crate::a::query::Query;
use crate::a::shape_error::ShapeError;
use std::clone::Clone;
use std::ops::Index;

#[test]
fn query_keeps_data_unchanged() {
    let data = vec![3.0, -1.0, 2.5, 0.0, 9.0, 8.0];
    let query = Query::new(3, data.clone()).unwrap();
    assert_eq!(query.dim(), 3);
    assert_eq!(query.tokens(), 2);
    assert_eq!(query.data(), &data[..]);
    assert_eq!(&query.data()[3..6], &[0.0, 9.0, 8.0]);
}
