use crate::a::access_method::AccessMethod;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum IndexError {
    InvalidVectorLength { len: usize, elem_size: usize },
    Unsupported(AccessMethod),
    NotFound,
    Backend(String),
}

#[cfg(test)]
#[path = "test/index_error.rs"]
mod tests;
