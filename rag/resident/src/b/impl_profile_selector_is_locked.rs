use crate::a::profile_selector::ProfileSelector;
use std::sync::atomic::Ordering;
use std::sync::atomic::Ordering::SeqCst;

impl ProfileSelector {
    pub(crate) fn is_locked(&self) -> bool {
        self.locked.load(SeqCst)
    }
}
