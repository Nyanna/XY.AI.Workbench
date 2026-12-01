use crate::a::access_error::AccessError;
use crate::c::materialize_error::MaterializeError;
use crate::b::tensor_ref_error::TensorRefError;
use std::option::Option::Some;
use std::option::Option;

impl std::error::Error for MaterializeError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            MaterializeError::Access(e) => Some(e),
            MaterializeError::Tensor(e) => Some(e),
        }
    }
}
