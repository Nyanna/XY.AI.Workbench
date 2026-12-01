use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::string::String;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum PoolNormError {
    UnsupportedPooling(String),
    ShapeMismatch(String),
    ZeroDimension,
}

#[cfg(test)]
#[path = "test/pool_norm_error.rs"]
mod tests;
