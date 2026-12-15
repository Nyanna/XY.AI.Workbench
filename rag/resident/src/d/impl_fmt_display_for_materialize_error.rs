use crate::a::access_error::AccessError;
use crate::c::materialize_error::MaterializeError;
use crate::b::tensor_ref_error::TensorRefError;
use std::fmt;
use crate::c::materialize_error::MaterializeError::Access;
use crate::c::materialize_error::MaterializeError::Tensor;
use std::fmt::Display;
use std::fmt::Formatter;
use std::fmt::Result;

impl Display for MaterializeError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            Access(e) => {
                write!(f, "materialization access failed: {e}")
            }
            Tensor(e) => {
                write!(f, "materialization tensor failed: {e}")
            }
        }
    }
}
