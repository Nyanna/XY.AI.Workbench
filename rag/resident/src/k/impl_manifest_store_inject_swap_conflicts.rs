use std::sync::atomic::Ordering::Release;
use crate::j::manifest_store::ManifestStore;

impl ManifestStore {
    pub(crate) fn inject_swap_conflicts(&self, n: u32) {
        self.pending_conflicts.store(n, Release);
    }
}
