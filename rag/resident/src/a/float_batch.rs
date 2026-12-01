use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

/// Row-major, dense. `data.len() == rows * cols`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct FloatBatch {
    pub(crate) rows: usize,
    pub(crate) cols: usize,
    pub(crate) data: Vec<f32>,
}
