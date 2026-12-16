use crate::c::materialize_error::MaterializeError::Tensor;
use crate::c::materialize_error::MaterializeError;
use crate::b::tensor_ref_error::TensorRefError;
use std::convert::From;

impl From<TensorRefError> for MaterializeError {
    fn from(e: TensorRefError) -> Self {
        Tensor(e)
    }
}
