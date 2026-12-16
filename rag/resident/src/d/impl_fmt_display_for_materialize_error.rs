use crate::a::access_error::AccessError;
use crate::c::materialize_error::MaterializeError;
use crate::b::tensor_ref_error::TensorRefError;
use std::fmt;

impl fmt::Display for MaterializeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            MaterializeError::Access(e) => {
                write!(f, "materialization access failed: {e}")
            }
            MaterializeError::Tensor(e) => {
                write!(f, "materialization tensor failed: {e}")
            }
        }
    }
}
