use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::default::Default;
use std::option::Option;
use std::string::String;

/// Location of an indexed chunk, stored as the meta of its index entry.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub(crate) struct ChunkMeta {
    /// Relative to `root`, '/'-separated.
    pub(crate) path: String,
    pub(crate) root: String,
    pub(crate) byte_start: u64,
    pub(crate) byte_end: u64,
    pub(crate) line_start: u32,
    pub(crate) line_end: u32,
    pub(crate) chunk: u32,
    pub(crate) file_len: u64,
    pub(crate) mtime_secs: i64,
    /// Absent in entries with second-resolution timestamps.
    pub(crate) mtime_nanos: Option<u32>,
}
