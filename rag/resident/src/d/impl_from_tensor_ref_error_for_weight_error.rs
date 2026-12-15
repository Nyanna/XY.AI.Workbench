use crate::b::tensor_ref_error::TensorRefError;
use crate::c::weight_error::WeightError;
use std::convert::From;
use crate::c::weight_error::WeightError::TensorRef;

impl From<TensorRefError> for WeightError {
    fn from(e: TensorRefError) -> Self {
        TensorRef(e)
    }
}
