use crate::a::projection::Projection;
use crate::a::projection_error::ProjectionError;
use crate::a::projection_error::ProjectionError::InputDimMismatch;
use std::iter::Iterator;
use std::option::Option::Some;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::vec::Vec;

impl Projection {
    pub(crate) fn apply(&self, vectors: &[Vec<f32>]) -> Result<Vec<Vec<f32>>, ProjectionError> {
        if let Some(bad) = vectors.iter().find(|v| v.len() != self.input_dim) {
            return Err(InputDimMismatch {
                expected: self.input_dim,
                actual: bad.len(),
            });
        }
        Ok(vectors.iter().map(|v| self.project(v)).collect())
    }
}

#[cfg(test)]
#[path = "test/impl_projection_apply.rs"]
mod tests;
