use std::ops::Range;
use std::path::PathBuf;
#[derive(Debug, Clone, PartialEq)]
pub struct SearchHit {
    pub path: PathBuf,
    pub byte_range: Range<u64>,
    /// One-based lines, with an exclusive end.
    pub line_range: Range<u32>,
    /// Position of the chunk within its file.
    pub chunk: u32,
    pub score: f32,
    /// The file changed after it was indexed.
    pub stale: bool,
    pub snippet: String,
}
