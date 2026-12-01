use crate::j::manifest_store::ManifestStore;
use std::sync::atomic::Ordering;

impl ManifestStore {
    pub(crate) fn take_conflict(&self) -> bool {
        self.pending_conflicts
            .try_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_sub(1))
            .is_ok()
    }
}
