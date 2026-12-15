use crate::c::materialize_error::MaterializeError;
use crate::b::tensor_ref_error::TensorRefError;
use std::convert::From;
use crate::c::materialize_error::MaterializeError::Tensor;

impl From<TensorRefError> for MaterializeError {
    fn from(e: TensorRefError) -> Self {
        Tensor(e)
    }
}
