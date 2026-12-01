use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
#[cfg(test)]
use crate::g::impl_cpu_measurer_new::a::impl_workload_build::a::impl_query_batch_from_queries::impl_query_batch_from_queries::tests::q_::q;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::option::Option::Some;
use std::vec::Vec;

#[test]
fn batch_push_keeps_order_and_indexes() {
    let mut b = QueryBatch::new(2).unwrap();
    b.push(q(2, 1)).unwrap();
    b.push(q(2, 3)).unwrap();
    assert_eq!(b.len(), 2);
    assert!(!b.is_empty());
    assert_eq!(b.tokens(0), Some(1));
    assert_eq!(b.tokens(1), Some(3));
    assert_eq!(b.data(1).unwrap().len(), 6);
    assert_eq!(b.get(0).unwrap().tokens(), 1);
    let tokens: Vec<usize> = b.iter().map(Query::tokens).collect();
    assert_eq!(tokens, vec![1, 3]);
    let via_ref: Vec<usize> = (&b).into_iter().map(Query::tokens).collect();
    assert_eq!(via_ref, tokens);
}
