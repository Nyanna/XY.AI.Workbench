use crate::a::entry_id::EntryId;
use crate::a::shared_bytes::SharedBytes;
use crate::a::stamp::Stamp;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ExportedEntry {
    pub(crate) id: EntryId,
    pub(crate) stamp: Stamp,
    pub(crate) vector: SharedBytes,
    pub(crate) meta: SharedBytes,
    pub(crate) checksum: u64,
}
