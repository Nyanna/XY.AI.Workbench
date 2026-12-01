use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_query_batch_from_queries::impl_query_batch_from_queries::tests::q_::q;
use std::clone::Clone;
use std::result::Result::Err;

#[test]
fn batch_push_rejects_dim_mismatch_and_stays_unchanged() {
    let mut b = QueryBatch::new(2).unwrap();
    b.push(q(2, 1)).unwrap();
    let before = b.clone();
    assert_eq!(
        b.push(q(3, 1)),
        Err(ShapeError::DimMismatch {
            expected: 2,
            got: 3
        })
    );
    assert_eq!(b, before);
}
