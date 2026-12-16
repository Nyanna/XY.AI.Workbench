use crate::j::manifest_store::ManifestStore;
use std::sync::atomic::Ordering;

impl ManifestStore {
    pub(crate) fn inject_swap_conflicts(&self, n: u32) {
        self.pending_conflicts.store(n, Ordering::Release);
    }
}
