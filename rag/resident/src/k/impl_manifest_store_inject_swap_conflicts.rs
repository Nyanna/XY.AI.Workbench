use crate::j::manifest_store::ManifestStore;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Release;

impl ManifestStore {
    pub(crate) fn inject_swap_conflicts(&self, n: u32) {
        self.pending_conflicts.store(n, Release);
    }
}
