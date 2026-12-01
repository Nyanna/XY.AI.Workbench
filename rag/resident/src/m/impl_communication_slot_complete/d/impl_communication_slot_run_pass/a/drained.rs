use crate::b::embedding_write::EmbeddingWrite;
use crate::b::kernel_hit::KernelHit;
use std::cmp::PartialEq;
use std::default::Default;
use std::vec::Vec;

/// Result of one consumer pass.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Drained {
    pub(crate) writes: Vec<EmbeddingWrite>,
    pub(crate) hits: Vec<KernelHit>,
}
