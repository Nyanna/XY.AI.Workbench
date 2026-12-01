use crate::d::snapshot::Snapshot;
use crate::a::snapshot_token::SnapshotToken;
use std::marker::Send;
use std::marker::Sync;
use std::option::Option;

pub(crate) trait SnapshotSource: Send + Sync {
    /// `None` when nothing changed. Does not alter the dirty state.
    fn snapshot(&self) -> Option<Snapshot>;
    /// Called only after a successful write; clears dirty state up to `token`.
    fn mark_saved(&self, token: SnapshotToken);
}
