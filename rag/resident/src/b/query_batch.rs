use crate::a::query::Query;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::vec::Vec;

/// Queries of one common dimension, in insertion order.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct QueryBatch {
    pub(crate) dim: u32,
    pub(crate) queries: Vec<Query>,
}
