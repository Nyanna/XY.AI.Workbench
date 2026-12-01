use crate::a::batch_key::BatchKey;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

/// Batch key and untruncated row lengths of a payload.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct BatchInfo {
    pub(crate) key: BatchKey,
    pub(crate) seq_lengths: Vec<usize>,
}
