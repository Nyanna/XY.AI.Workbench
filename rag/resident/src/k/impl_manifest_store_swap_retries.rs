use crate::j::manifest_store::ManifestStore;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::Relaxed;

impl ManifestStore {
    pub(crate) fn swap_retries(&self) -> u64 {
        self.retries.load(Relaxed)
    }
}
