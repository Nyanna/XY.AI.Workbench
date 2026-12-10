use crate::d::snapshot::Snapshot;
use crate::c::snapshot_entry::SnapshotEntry;
use crate::a::snapshot_token::SnapshotToken;
use crate::a::stamp::Stamp;
#[cfg(test)]
use crate::s::impl_resident_open::a::impl_resident_core_open::b::impl_index_store_open::a::impl_store_source_new::tests::entry_index_fn::entryIndex;
use std::iter::IntoIterator;
use std::iter::Iterator;
use std::vec::Vec;

pub(crate) fn snapshot(ids: impl IntoIterator<Item = u64>, token: u64) -> Snapshot {
    let entries: Vec<SnapshotEntry> = ids.into_iter().map(|id| entryIndex(id, id)).collect();
    let max_stamp = entries.iter().map(|e| e.stamp.0).max().unwrap_or(0);
    Snapshot {
        token: SnapshotToken(token),
        max_stamp,
        entries,
    }
}
