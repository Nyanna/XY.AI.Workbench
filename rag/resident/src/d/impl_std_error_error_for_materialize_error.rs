use crate::a::access_error::AccessError;
use crate::c::materialize_error::MaterializeError;
use crate::b::tensor_ref_error::TensorRefError;
use std::option::Option::Some;
use std::option::Option;
use crate::c::materialize_error::MaterializeError::Access;
use crate::c::materialize_error::MaterializeError::Tensor;
use std::error::Error;

impl Error for MaterializeError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Access(e) => Some(e),
            Tensor(e) => Some(e),
        }
    }
}
