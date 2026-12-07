use std::ops::Range;

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Chunk {
    pub(crate) byte_range: Range<usize>,
    pub(crate) line_range: Range<usize>,
    pub(crate) index: usize,
}
