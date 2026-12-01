use std::clone::Clone;
use std::cmp::PartialEq;
use std::marker::Copy;

/// One hit: byte offset of the slot and its score.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct HitTopk {
    pub(crate) offset: u64,
    pub(crate) score: f32,
}
