use std::marker::Send;
use std::marker::Sync;

/// Replaceable layout of entries within segments.
pub(crate) trait GeometryLoadStrategy: Send + Sync {
    fn segment_of(&self, entry: u64) -> u64;
    fn entry_size(&self, entry: u64) -> u64;
    fn segment_size(&self, segment: u64) -> u64;
}
