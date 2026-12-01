use crate::a::profile_selector::ProfileSelector;
use std::sync::atomic::Ordering;

impl ProfileSelector {
    pub(crate) fn is_locked(&self) -> bool {
        self.locked.load(Ordering::SeqCst)
    }
}
