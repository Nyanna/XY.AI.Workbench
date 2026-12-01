use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl QueryBatch {
    pub(crate) fn from_queries(
        dim: u32,
        queries: Vec<Query>,
    ) -> Result<QueryBatch, ShapeError> {
        let mut batch = QueryBatch::new(dim)?;
        batch.queries.reserve(queries.len());
        for q in queries {
            batch.push(q)?;
        }
        Ok(batch)
    }
}

#[cfg(test)]
#[path = "test/impl_query_batch_from_queries.rs"]
mod tests;
