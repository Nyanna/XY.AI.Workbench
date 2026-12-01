use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_query_batch_from_queries::impl_query_batch_from_queries::tests::q_::q;
use std::option::Option::None;

#[test]
fn batch_out_of_range_is_none() {
    let mut b = QueryBatch::new(2).unwrap();
    assert!(b.get(0).is_none());
    b.push(q(2, 1)).unwrap();
    assert!(b.get(1).is_none());
    assert_eq!(b.tokens(1), None);
    assert_eq!(b.data(1), None);
    assert_eq!(b.tokens(usize::MAX), None);
}
