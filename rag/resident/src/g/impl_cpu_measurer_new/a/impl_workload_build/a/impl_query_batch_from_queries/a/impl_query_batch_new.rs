use crate::a::shape_error::ShapeError::ZeroDim;
use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl QueryBatch {
    pub(crate) fn new(dim: u32) -> Result<QueryBatch, ShapeError> {
        if dim == 0 {
            return Err(ZeroDim);
        }
        Ok(QueryBatch {
            dim,
            queries: Vec::new(),
        })
    }
}

#[cfg(test)]
#[path = "test/impl_query_batch_new.rs"]
mod tests;
