use crate::j::manifest_store::ManifestStore;
use std::sync::atomic::Ordering;

impl ManifestStore {
    pub(crate) fn swap_retries(&self) -> u64 {
        self.retries.load(Ordering::Relaxed)
    }
}
