use crate::a::query::Query;
use crate::a::shape_error::ShapeError;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Query {
    pub(crate) fn new(dim: u32, data: Vec<f32>) -> Result<Query, ShapeError> {
        if dim == 0 {
            return Err(ShapeError::ZeroDim);
        }
        if data.is_empty() {
            return Err(ShapeError::EmptyData);
        }
        if data.len() % dim as usize != 0 {
            return Err(ShapeError::NotMultipleOfDim {
                len: data.len(),
                dim,
            });
        }
        Ok(Query { dim, data })
    }
}

#[cfg(test)]
#[path = "test/impl_query_new.rs"]
mod tests;
