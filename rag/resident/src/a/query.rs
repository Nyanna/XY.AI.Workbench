use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

/// Token matrix (tokens x dim), row-major.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Query {
    pub(crate) dim: u32,
    pub(crate) data: Vec<f32>,
}
