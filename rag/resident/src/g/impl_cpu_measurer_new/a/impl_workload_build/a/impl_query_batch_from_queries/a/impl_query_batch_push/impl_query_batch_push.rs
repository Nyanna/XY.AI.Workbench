use crate::a::query::Query;
use crate::b::query_batch::QueryBatch;
use crate::a::shape_error::ShapeError;
use crate::a::shape_error::ShapeError::DimMismatch;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;

impl QueryBatch {
    pub(crate) fn push(&mut self, q: Query) -> Result<(), ShapeError> {
        if q.dim() != self.dim {
            return Err(DimMismatch {
                expected: self.dim,
                got: q.dim(),
            });
        }
        self.queries.push(q);
        Ok(())
    }
}
