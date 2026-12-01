use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct PoolNormOutput {
    pub(crate) vectors: Vec<f32>,
    pub(crate) num_vectors: usize,
    pub(crate) degenerate_count: usize,
}

#[cfg(test)]
#[path = "test/pool_norm_output.rs"]
mod tests;
