use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
use std::iter::Iterator;

pub(crate) fn batchWork(queries: usize) -> QueryBatch {
    let qs = (0..queries)
        .map(|_| Query::new(1, vec![1.0]).unwrap())
        .collect();
    QueryBatch::from_queries(1, qs).unwrap()
}
