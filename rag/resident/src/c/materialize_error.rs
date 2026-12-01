use crate::a::access_error::AccessError;
use crate::b::tensor_ref_error::TensorRefError;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum MaterializeError {
    Access(AccessError),
    Tensor(TensorRefError),
}
