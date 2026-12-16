use std::sync::atomic::Ordering::Relaxed;
use crate::j::manifest_store::ManifestStore;

impl ManifestStore {
    pub(crate) fn swap_retries(&self) -> u64 {
        self.retries.load(Relaxed)
    }
}
