use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_query_batch_from_queries::impl_query_batch_from_queries::tests::q_::q;
use std::result::Result::Err;

#[test]
fn batch_from_queries_stops_at_first_error() {
    let r = QueryBatch::from_queries(2, vec![q(2, 1), q(4, 1), q(5, 1)]);
    assert_eq!(
        r,
        Err(ShapeError::DimMismatch {
            expected: 2,
            got: 4
        })
    );
}
