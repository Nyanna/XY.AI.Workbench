use std::cmp::Eq;
use std::cmp::PartialEq;
use std::ops::Range;
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct ChunkChunk {
    pub(crate) byte_range: Range<usize>,
    pub(crate) line_range: Range<usize>,
    pub(crate) index: usize,
    pub(crate) tokens: Vec<u32>,
}
