use crate::c::snapshot_entry::SnapshotEntry;
use crate::a::snapshot_token::SnapshotToken;
use std::clone::Clone;
use std::vec::Vec;

/// Consistent snapshot; `entries` is ascending by `id` without duplicates.
#[derive(Debug, Clone)]
pub(crate) struct Snapshot {
    pub(crate) token: SnapshotToken,
    pub(crate) max_stamp: u64,
    pub(crate) entries: Vec<SnapshotEntry>,
}
