use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::option::Option;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PoolConfig {
    pub(crate) min_workers: usize,
    pub(crate) max_workers: Option<usize>,
}
