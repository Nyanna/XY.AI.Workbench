use std::sync::atomic::Ordering::SeqCst;
use crate::a::profile_selector::ProfileSelector;

impl ProfileSelector {
    /// Releases the latch; returns true iff it was locked before.
    pub(crate) fn unlock(&self) -> bool {
        self.locked.swap(false, SeqCst)
    }
}
