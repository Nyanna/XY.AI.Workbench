use std::clone::Clone;
use std::cmp::PartialEq;
use std::option::Option;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Projection {
    pub(crate) weight: Vec<f32>,
    pub(crate) bias: Option<Vec<f32>>,
    pub(crate) input_dim: usize,
    pub(crate) output_dim: usize,
}
