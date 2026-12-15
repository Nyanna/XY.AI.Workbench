use crate::j::manifest_store::ManifestStore;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::AcqRel;
use std::sync::atomic::Ordering::Acquire;

impl ManifestStore {
    pub(crate) fn take_conflict(&self) -> bool {
        self.pending_conflicts
            .try_update(AcqRel, Acquire, |n| n.checked_sub(1))
            .is_ok()
    }
}
