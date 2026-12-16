use crate::c::weight_error::WeightError::TensorRef;
use crate::b::tensor_ref_error::TensorRefError;
use crate::c::weight_error::WeightError;
use std::convert::From;

impl From<TensorRefError> for WeightError {
    fn from(e: TensorRefError) -> Self {
        TensorRef(e)
    }
}
