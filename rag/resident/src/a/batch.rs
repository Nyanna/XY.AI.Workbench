use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Batch {
    pub(crate) rows: usize,
    pub(crate) seq_len: usize,
    pub(crate) input_ids: Vec<u32>,
    pub(crate) attention_mask: Vec<u32>,
    pub(crate) positions: Vec<u32>,
}
