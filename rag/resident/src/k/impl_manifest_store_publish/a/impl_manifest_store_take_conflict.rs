use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;
use crate::j::manifest_store::ManifestStore;

impl ManifestStore {
    pub(crate) fn take_conflict(&self) -> bool {
        self.pending_conflicts
            .try_update(AcqRel, Acquire, |n| n.checked_sub(1))
            .is_ok()
    }
}
