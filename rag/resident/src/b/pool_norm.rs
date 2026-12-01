use crate::a::normalization::Normalization;
use crate::a::pooling::Pooling;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::marker::Copy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PoolNorm {
    pub(crate) pooling: Pooling,
    pub(crate) normalization: Normalization,
    pub(crate) dim: usize,
}
