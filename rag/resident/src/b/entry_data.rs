use crate::a::shared_bytes::SharedBytes;
use crate::a::source_ref::SourceRef;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EntryData {
    pub(crate) vector: SharedBytes,
    pub(crate) source: SourceRef,
    pub(crate) checksum: u64,
}

#[cfg(test)]
#[path = "test/entry_data.rs"]
mod tests;
