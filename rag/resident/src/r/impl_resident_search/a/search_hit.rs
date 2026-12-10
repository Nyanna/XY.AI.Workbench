use std::clone::Clone;
use std::cmp::PartialEq;
use std::ops::Range;
use std::path::PathBuf;
use std::string::String;

/// An indexed source location ranked by cosine similarity on L2-normalized embeddings.
/// Line numbers are one-based; byte offsets are zero-based. Both ranges have exclusive ends.
/// `stale` indicates an out-of-date engine hit or a source that could not be verified and read.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SearchHit {
    pub(crate) path: PathBuf,
    pub(crate) byte_range: Range<u64>,
    pub(crate) line_range: Range<u32>,
    /// Position of the chunk within its file.
    pub(crate) chunk: u32,
    pub(crate) score: f32,
    pub(crate) stale: bool,
    /// Up to 400 Unicode characters; empty if the source changed or could not be read.
    pub(crate) snippet: String,
}
