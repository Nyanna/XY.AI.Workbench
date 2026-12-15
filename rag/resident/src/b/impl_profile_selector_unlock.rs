use crate::a::profile_selector::ProfileSelector;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl ProfileSelector {
    /// Releases the latch; returns true iff it was locked before.
    pub(crate) fn unlock(&self) -> bool {
        self.locked.swap(false, SeqCst)
    }
}
