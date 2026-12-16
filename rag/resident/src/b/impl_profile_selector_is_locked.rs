use std::sync::atomic::Ordering::SeqCst;
use crate::a::profile_selector::ProfileSelector;

impl ProfileSelector {
    pub(crate) fn is_locked(&self) -> bool {
        self.locked.load(SeqCst)
    }
}
