use crate::h::impl_snapshot_source_for_store_source::a::exported_entry::ExportedEntry;
use std::clone::Clone;
use std::cmp::Eq;
use std::cmp::PartialEq;
use std::vec::Vec;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Exported {
    pub(crate) seq: u64,
    pub(crate) max_stamp: u64,
    pub(crate) entries: Vec<ExportedEntry>,
}
