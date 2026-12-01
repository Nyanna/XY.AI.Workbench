use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_query_batch_from_queries::impl_query_batch_from_queries::tests::q_::q;
use std::option::Option::Some;
use std::result::Result::Err;

#[test]
fn batch_from_queries() {
    let b = QueryBatch::from_queries(2, vec![q(2, 1), q(2, 2)]).unwrap();
    assert_eq!(b.len(), 2);
    assert_eq!(b.tokens(1), Some(2));
    assert_eq!(
        QueryBatch::from_queries(0, vec![]),
        Err(ShapeError::ZeroDim)
    );
    assert!(QueryBatch::from_queries(2, vec![]).unwrap().is_empty());
}
