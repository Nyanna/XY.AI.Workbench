use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EncodedSequence {
    pub(crate) ids: Vec<u32>,
    /// Same length as `ids`; every entry is 1 (padded query positions included).
    pub(crate) attention_mask: Vec<u32>,
}

#[cfg(test)]
#[path = "test/encoded_sequence.rs"]
mod tests;
